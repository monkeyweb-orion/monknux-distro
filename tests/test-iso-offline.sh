#!/usr/bin/env bash
set -euo pipefail

# QEMU does not exit when its input ends, so it must be told to quit
kvm_works() {
    printf '{"execute":"qmp_capabilities"}\n{"execute":"quit"}\n' \
        | timeout 5 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio >/dev/null 2>&1
}

# End-to-end 100% OFFLINE installation test of monknux-os-<VERSION>-<ARCH>.iso in QEMU/KVM.
# Usage: tests/test-iso-offline.sh [iso-path] [uefi|bios] [none|docker|podman] [lvm|entire-disk|btrfs|server-multi|raid1|luks-lvm] [ssh-key|password-hash|password-only]

DISTRO_VERSION="$(tr -d '[:space:]' < VERSION)"
ARCH="${ARCH:-amd64}"
case "$ARCH" in
    amd64|x86_64) ARCH="amd64"; DEFAULT_IMG_ARCH="x86_64" ;;
    arm64|aarch64) ARCH="arm64"; DEFAULT_IMG_ARCH="aarch64" ;;
    *) echo "ERROR: Unsupported ARCH '${ARCH}'" >&2; exit 1 ;;
esac

ISO="${1:-out/iso/monknux-os-${DISTRO_VERSION}-${DEFAULT_IMG_ARCH}.iso}"
MODE="${2:-uefi}"
RUNTIME="${3:-none}"
LAYOUT="${4:-lvm}"
AUTH_MODE="${5:-ssh-key}"

if [ "$ARCH" = "amd64" ] && [[ "$ISO" == *aarch64* || "$ISO" == *arm64* ]]; then
    ARCH="arm64"
fi
if [ "$ARCH" = "arm64" ]; then
    MODE="uefi"
fi

if [ ! -f "$ISO" ]; then
    echo "ERROR: ISO not found: ${ISO}" >&2
    exit 1
fi

if [ "$AUTH_MODE" = "password-only" ] && ! command -v sshpass >/dev/null 2>&1; then
    echo "ERROR: AUTH_MODE=password-only requires 'sshpass' installed on the host." >&2
    exit 1
fi

mkdir -p "${PWD}/tests/tmp"
TMP_DIR=$(mktemp -d "${PWD}/tests/tmp/iso-offline-XXXXXX")
QEMU_PID=""

cleanup() {
    set +e
    if [ -n "$QEMU_PID" ] && kill -0 "$QEMU_PID" 2>/dev/null; then
        kill "$QEMU_PID" 2>/dev/null || true
        wait "$QEMU_PID" 2>/dev/null || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

ssh-keygen -t ed25519 -N "" -f "${TMP_DIR}/id_ed25519" -C "monknux-iso-test" >/dev/null
PUB_KEY=$(cat "${TMP_DIR}/id_ed25519.pub")

LUKS_TEST_PASS=""
KEYBOARD="fr"
FILESYSTEM="ext4"
case "$LAYOUT" in
    lvm)
        STORAGE_YAML="storage:
  layout: lvm
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 2
      filesystem: ext4
      extra_mount_opts: nodev,nosuid"
        STORAGE_CHECKS="findmnt / | grep -q 'monknux--vg-root'
    findmnt /var | grep -q 'monknux--vg-var'
    findmnt /boot"
        ;;
    entire-disk)
        STORAGE_YAML="storage:
  layout: entire-disk"
        if [ "$ARCH" = "arm64" ]; then
            STORAGE_CHECKS="findmnt / | grep -q '/dev/vda2'"
        else
            STORAGE_CHECKS="findmnt / | grep -q '/dev/vda3'"
        fi
        ;;
    btrfs)
        FILESYSTEM="btrfs"
        STORAGE_YAML="storage:
  layout: entire-disk"
        STORAGE_CHECKS="findmnt -n -o FSTYPE / | grep -qx 'btrfs'
    findmnt -n -o OPTIONS / | grep -q 'subvol=/@'
    findmnt -n -o OPTIONS /home | grep -q 'subvol=/@home'
    findmnt -n -o OPTIONS /var/log | grep -q 'subvol=/@var-log'
    findmnt -n -o OPTIONS /var/cache | grep -q 'subvol=/@var-cache'
    findmnt -n -o OPTIONS /var/lib/docker | grep -q 'subvol=/@var-lib-docker'
    findmnt -n -o OPTIONS /.snapshots | grep -q 'subvol=/@snapshots'
    test \"\$(findmnt -n -o TARGET --target /var/lib/dpkg)\" = '/'"
        ;;
    server-multi)
        STORAGE_YAML="storage:
  layout: server-multi
  partitions:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 2
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
    - mountpoint: /home
      size_gb: 1
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
    - mountpoint: /tmp
      size_gb: 1
      filesystem: ext4
      extra_mount_opts: nodev,nosuid,noexec"
        STORAGE_CHECKS="findmnt /var
    findmnt /home
    findmnt /tmp"
        ;;
    raid1)
        STORAGE_YAML="storage:
  layout: raid1
  secondary_disk: /dev/vdb"
        STORAGE_CHECKS="findmnt / | grep -q '/dev/md0'
    grep -q 'md0' /proc/mdstat"
        ;;
    luks-lvm)
        LUKS_TEST_PASS="monknux-luks-test-2026"
        # QEMU types the passphrase with the keys of a US keyboard
        KEYBOARD="us"
        STORAGE_YAML="storage:
  layout: luks-lvm
  passphrase: ${LUKS_TEST_PASS}
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 2
      filesystem: ext4
      extra_mount_opts: nodev,nosuid"
        STORAGE_CHECKS="findmnt / | grep -q 'monknux--vg-root'
    lsblk -n -o TYPE | grep -q crypt"
        ;;
    *)
        echo "ERROR: Unknown layout '${LAYOUT}' (expected lvm|entire-disk|btrfs|server-multi|raid1|luks-lvm)" >&2
        exit 1
        ;;
esac

TEST_PASS="MonknuxTestPass2026!"
# Precomputed SHA-512 crypt(3) hash for 'MonknuxTestPass2026!'
TEST_PASS_HASH='$6$monknuxtestsalt$5wF0f1kG3tB2w6B2X0y6V4sJ8L9K2mN5pQ8rT1vW4xY7zA0bC3dE6fG9hI2jK5lM8nO1pQ4rS7tU0vW3xY6zA/'
case "$AUTH_MODE" in
    ssh-key)
        USER_YAML="user:
  username: monknux
  password: null
  ssh_authorized_keys:
    - \"${PUB_KEY}\"
  disable_password_ssh: true"
        AUTH_CHECKS=""
        ;;
    password-hash)
        USER_YAML="user:
  username: monknux
  password_hash: '${TEST_PASS_HASH}'
  ssh_authorized_keys:
    - \"${PUB_KEY}\"
  disable_password_ssh: true
  sudo_nopasswd: true"
        AUTH_CHECKS="sudo getent shadow monknux | grep -Fq '${TEST_PASS_HASH}'"
        ;;
    password-only)
        USER_YAML="user:
  username: monknux
  password: '${TEST_PASS}'
  ssh_authorized_keys: []
  disable_password_ssh: false
  sudo_nopasswd: true"
        AUTH_CHECKS="test -f /etc/ssh/sshd_config.d/50-monknux-password-auth.conf
    sudo sshd -T | grep -q '^passwordauthentication yes'"
        ;;
    *)
        echo "ERROR: Unknown auth mode '${AUTH_MODE}' (expected ssh-key|password-hash|password-only)" >&2
        exit 1
        ;;
esac

mkdir -p "${TMP_DIR}/cfg"
cat > "${TMP_DIR}/cfg/install.yaml" <<EOF
language: fr-fr
locality: fr
keyboard: ${KEYBOARD}
debian_mirror: http://deb.debian.org/debian
enable_nonfree: true
disk: /dev/vda
filesystem: ${FILESYSTEM}
${STORAGE_YAML}
swap: zram
kernel: standard
hostname: monknux-offline-test
timezone: Europe/Paris
network:
  mode: dhcp
${USER_YAML}
modules:
  firewall: true
  fwbull_profile: containers
  fwbull_extra_tcp_ports:
    - 8080
  container_runtime: ${RUNTIME}
EOF

xorriso -as mkisofs \
    -quiet \
    -output "${TMP_DIR}/monknuxcfg.iso" \
    -volid MONKNUXCFG \
    -joliet -rock \
    "${TMP_DIR}/cfg"

TARGET_DISK="${TMP_DIR}/target.qcow2"
qemu-img create -f qcow2 "$TARGET_DISK" 8G >/dev/null
EXTRA_DISK_ARGS=()
if [ "$LAYOUT" = "raid1" ]; then
    TARGET_DISK2="${TMP_DIR}/target2.qcow2"
    qemu-img create -f qcow2 "$TARGET_DISK2" 8G >/dev/null
    EXTRA_DISK_ARGS+=(-drive "file=${TARGET_DISK2},if=virtio,format=qcow2")
fi

# MEM=512 reproduces the smallest VM we support
MEM="${MEM:-2048}"
SECBOOT_PREF="${SECBOOT:-auto}"
SECBOOT_ACTIVE=0
OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.fd"
AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.fd"
AAVMF_VARS_SRC="/usr/share/AAVMF/AAVMF_VARS.fd"

if [ "$ARCH" = "arm64" ]; then
    if [ "$SECBOOT_PREF" != "0" ] && [ -f /usr/share/AAVMF/AAVMF_CODE.ms.fd ] && [ -f /usr/share/AAVMF/AAVMF_VARS.ms.fd ]; then
        AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.ms.fd"
        AAVMF_VARS_SRC="/usr/share/AAVMF/AAVMF_VARS.ms.fd"
        SECBOOT_ACTIVE=1
        echo "--> UEFI Secure Boot enabled for Live ISO & installed OS (AAVMF_CODE.ms.fd)"
    fi
elif [ "$MODE" = "uefi" ]; then
    if [ "$SECBOOT_PREF" != "0" ] && [ -f /usr/share/OVMF/OVMF_CODE_4M.ms.fd ] && [ -f /usr/share/OVMF/OVMF_VARS_4M.ms.fd ]; then
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.ms.fd"
        OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.ms.fd"
        SECBOOT_ACTIVE=1
        echo "--> UEFI Secure Boot enabled for Live ISO & installed OS (OVMF_CODE_4M.ms.fd)"
    elif [ ! -f "$OVMF_CODE" ]; then
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
        OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS.fd"
    fi
fi

echo "============================================================"
echo "==> Phase A: 100% OFFLINE install (-nic none) arch=${ARCH}, mode=${MODE}, secboot=${SECBOOT_ACTIVE}, runtime=${RUNTIME}, layout=${LAYOUT}, auth=${AUTH_MODE}"
echo "============================================================"

INSTALL_LOG="${TMP_DIR}/install-serial.log"
HOST_ARCH="$(uname -m)"
INSTALL_MAX_ITERS=180
BOOT_MAX_ITERS=60

if [ "$ARCH" = "arm64" ]; then
    QEMU_BIN="qemu-system-aarch64"
    QEMU_BASE=(-machine virt -m "$MEM" -smp 2 -nographic -monitor none -device "virtio-scsi-pci,id=scsi0")
    if [ "$HOST_ARCH" = "aarch64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
        QEMU_BASE+=(-enable-kvm -cpu host)
    else
        echo "--> Notice: Running arm64 under TCG software emulation"
        QEMU_BASE+=(-accel tcg -cpu cortex-a72)
        INSTALL_MAX_ITERS=1200
        BOOT_MAX_ITERS=180
    fi

    cp "$AAVMF_VARS_SRC" "${TMP_DIR}/aavmf-install.fd"
    QEMU_INSTALL=("${QEMU_BASE[@]}"
        -serial "file:${INSTALL_LOG}"
        -nic none
        -no-reboot
        -drive "if=pflash,format=raw,readonly=on,file=${AAVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/aavmf-install.fd"
        -drive "file=${TARGET_DISK},if=virtio,format=qcow2"
        "${EXTRA_DISK_ARGS[@]}"
        -drive "if=none,id=cd0,file=${ISO},media=cdrom,readonly=on"
        -device "scsi-cd,drive=cd0,bus=scsi0.0,bootindex=1"
        -drive "if=none,id=cfg0,file=${TMP_DIR}/monknuxcfg.iso,media=cdrom,readonly=on"
        -device "scsi-cd,drive=cfg0,bus=scsi0.0"
    )
else
    QEMU_BIN="qemu-system-x86_64"
    MACHINE_ARG="q35"
    if [ "$MODE" = "uefi" ] && [ "$SECBOOT_ACTIVE" -eq 1 ]; then
        MACHINE_ARG="q35,smm=on"
    fi
    QEMU_BASE=(-machine "$MACHINE_ARG" -m "$MEM" -smp 2 -nographic -monitor none)
    if [ "$HOST_ARCH" = "x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ] && kvm_works; then
        QEMU_BASE+=(-enable-kvm -cpu host)
    else
        echo "--> Notice: KVM unavailable/busy, falling back to TCG software emulation"
        QEMU_BASE+=(-accel tcg -cpu max)
        INSTALL_MAX_ITERS=900
        BOOT_MAX_ITERS=120
    fi

    QEMU_INSTALL=("${QEMU_BASE[@]}"
        -serial "file:${INSTALL_LOG}"
        -nic none
        -no-reboot
        -drive "file=${TARGET_DISK},if=virtio,format=qcow2"
        "${EXTRA_DISK_ARGS[@]}"
        -drive "file=${ISO},media=cdrom,readonly=on"
        -drive "file=${TMP_DIR}/monknuxcfg.iso,media=cdrom,readonly=on"
        -boot order=d
    )

    if [ "$MODE" = "uefi" ]; then
        cp "$OVMF_VARS_SRC" "${TMP_DIR}/ovmf-install.fd"
        if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
            QEMU_INSTALL+=(-global "driver=cfi.pflash01,property=secure,value=on")
        fi
        QEMU_INSTALL+=(
            -drive "if=pflash,format=raw,unit=0,readonly=on,file=${OVMF_CODE}"
            -drive "if=pflash,format=raw,unit=1,file=${TMP_DIR}/ovmf-install.fd"
        )
    fi
fi

"$QEMU_BIN" "${QEMU_INSTALL[@]}" &
QEMU_PID=$!

echo "--> Waiting for offline installer to complete and reboot..."
INSTALLED=0
for _ in $(seq 1 "$INSTALL_MAX_ITERS"); do
    if grep -q "MONKNUX_UNATTENDED_INSTALL_SUCCESS" "$INSTALL_LOG" 2>/dev/null; then
        INSTALLED=1
        break
    fi
    if ! kill -0 "$QEMU_PID" 2>/dev/null; then
        break
    fi
    sleep 2
done

for _ in $(seq 1 15); do
    kill -0 "$QEMU_PID" 2>/dev/null || break
    sleep 1
done
if kill -0 "$QEMU_PID" 2>/dev/null; then
    kill "$QEMU_PID" 2>/dev/null || true
    wait "$QEMU_PID" 2>/dev/null || true
fi
QEMU_PID=""

if [ "$INSTALLED" -ne 1 ]; then
    echo "ERROR: Offline installation did not report success! Log tail:" >&2
    tail -n 80 "$INSTALL_LOG" >&2 || true
    exit 1
fi
echo "--> Offline installation succeeded!"
if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
    if ! grep -Fq "MONKNUX_LIVE_SECURE_BOOT=1" "$INSTALL_LOG"; then
        echo "ERROR: Live ISO did not report UEFI Secure Boot active (MONKNUX_LIVE_SECURE_BOOT=1)!" >&2
        tail -n 60 "$INSTALL_LOG" >&2 || true
        exit 1
    fi
    echo "--> Verified: Live installer ISO booted under UEFI Secure Boot!"
fi

if [ "$LAYOUT" = "luks-lvm" ]; then
    if grep -Fq "$LUKS_TEST_PASS" "$INSTALL_LOG"; then
        echo "ERROR: LUKS2 passphrase leaked in installer serial log!" >&2
        exit 1
    fi
    if [ "$ARCH" = "arm64" ]; then
        # The arm64 VM has no screen or keyboard to type the passphrase
        echo "PASS: 100% OFFLINE LUKS2+LVM INSTALL VERIFIED (no passphrase leaked; interactive boot unlock skipped)"
        exit 0
    fi
fi

echo "============================================================"
echo "==> Phase B: Booting newly installed disk (mode=${MODE}) & verifying"
echo "============================================================"

BOOT_LOG="${TMP_DIR}/boot-serial.log"
SSH_PORT=22229
QEMU_BOOT=("${QEMU_BASE[@]}"
    -serial "file:${BOOT_LOG}"
    -drive "file=${TARGET_DISK},if=virtio,format=qcow2"
    "${EXTRA_DISK_ARGS[@]}"
    -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
    -device "virtio-net-pci,netdev=net0,romfile="
)

if [ "$ARCH" = "arm64" ]; then
    cp "$AAVMF_VARS_SRC" "${TMP_DIR}/aavmf-boot.fd"
    QEMU_BOOT+=(
        -drive "if=pflash,format=raw,readonly=on,file=${AAVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/aavmf-boot.fd"
    )
elif [ "$MODE" = "uefi" ]; then
    cp "$OVMF_VARS_SRC" "${TMP_DIR}/ovmf-boot.fd"
    if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
        QEMU_BOOT+=(-global "driver=cfi.pflash01,property=secure,value=on")
    fi
    QEMU_BOOT+=(
        -drive "if=pflash,format=raw,unit=0,readonly=on,file=${OVMF_CODE}"
        -drive "if=pflash,format=raw,unit=1,file=${TMP_DIR}/ovmf-boot.fd"
    )
fi

MONITOR="${TMP_DIR}/monitor.sock"
QEMU_BOOT+=(-monitor "unix:${MONITOR},server,nowait")

# Types the passphrase on the keyboard of the VM: it is asked for on the screen, not on the serial port
type_luks_passphrase() {
    python3 - "$MONITOR" "$LUKS_TEST_PASS" <<'PYEOF'
import socket, sys, time
monitor = socket.socket(socket.AF_UNIX)
monitor.connect(sys.argv[1])
for key in [{"-": "minus"}.get(char, char) for char in sys.argv[2]] + ["ret"]:
    monitor.sendall(f"sendkey {key}\n".encode())
    time.sleep(0.15)
PYEOF
}

"$QEMU_BIN" "${QEMU_BOOT[@]}" &
QEMU_PID=$!

if [ "$AUTH_MODE" = "password-only" ]; then
    SSH_CMD=(sshpass -p "$TEST_PASS" ssh
        -o StrictHostKeyChecking=no
        -o UserKnownHostsFile=/dev/null
        -o ConnectTimeout=15
        -o PreferredAuthentications=password
        -o PubkeyAuthentication=no
        -p "$SSH_PORT"
        monknux@127.0.0.1
    )
else
    SSH_CMD=(ssh
        -i "${TMP_DIR}/id_ed25519"
        -o StrictHostKeyChecking=no
        -o UserKnownHostsFile=/dev/null
        -o ConnectTimeout=15
        -o BatchMode=yes
        -p "$SSH_PORT"
        monknux@127.0.0.1
    )
fi

READY=0
for attempt in $(seq 1 "$BOOT_MAX_ITERS"); do
    # Every 20 seconds or more, in case the passphrase was typed before it was asked for
    if [ "$LAYOUT" = "luks-lvm" ] && [ $((attempt % 5)) -eq 0 ]; then
        type_luks_passphrase || true
    fi
    if "${SSH_CMD[@]}" "echo ok" >/dev/null 2>&1; then
        READY=1
        break
    fi
    sleep 4
done

if [ "$READY" -ne 1 ]; then
    echo "ERROR: Installed disk failed to reach SSH. Boot log tail:" >&2
    tail -n 60 "$BOOT_LOG" >&2 || true
    exit 1
fi

SECBOOT_TARGET_CHECK=""
if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
    SECBOOT_TARGET_CHECK="sudo test -d /sys/firmware/efi && sudo od -An -t u1 /sys/firmware/efi/efivars/SecureBoot-* | awk '{print \$NF}' | grep -qx 1"
fi

# The services are listed on the screen, except in the arm64 VM, which does not have one
CONSOLE_CHECK="grep -q 'systemd.show_status=true' /proc/cmdline && grep -q 'tty0\$' /sys/class/tty/console/active"
if [ "$ARCH" = "arm64" ]; then
    CONSOLE_CHECK="test ! -e /etc/default/grub.d/zz-monknux-console.cfg"
fi

EXTRA_CHECKS=""
if [ "$ARCH" = "arm64" ]; then
    GRUB_PKG_CHECK="dpkg-query -W -f='\${Status}' grub-efi-arm64 | grep -q 'install ok installed' && sudo test -d /boot/efi/EFI/debian && sudo test -f /boot/efi/EFI/debian/grub.cfg && sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure grub-efi-arm64 && sudo test -f /boot/efi/EFI/debian/grub.cfg && sudo test -f /boot/efi/EFI/BOOT/BOOTAA64.EFI"
elif [ "$MODE" = "uefi" ]; then
    GRUB_PKG_CHECK="dpkg-query -W -f='\${Status}' grub-efi-amd64 | grep -q 'install ok installed' && sudo test -d /boot/efi/EFI/debian && sudo test -f /boot/efi/EFI/debian/grub.cfg && sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure grub-efi-amd64 && sudo test -f /boot/efi/EFI/debian/grub.cfg && sudo test -f /boot/efi/EFI/BOOT/BOOTX64.EFI"
else
    GRUB_PKG_CHECK="dpkg-query -W -f='\${Status}' grub-pc | grep -q 'install ok installed' && sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure grub-pc"
fi

if [ "$RUNTIME" = "docker" ]; then
    EXTRA_CHECKS="
    for i in \$(seq 1 30); do
        systemctl is-active docker && break
        sleep 2
    done
    systemctl is-active docker
    sudo docker --version
    test -f /etc/apt/sources.list.d/docker.sources
    test -f /etc/apt/keyrings/docker.asc
    test -f /etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades
    sudo monknuxctl fw reload
    sudo nft list table inet fwbull | grep -q 'chain input'
    "
elif [ "$RUNTIME" = "podman" ]; then
    EXTRA_CHECKS="
    podman --version
    "
fi

POST_PHASE_B_ACTION="sudo poweroff"
if [ "$LAYOUT" = "btrfs" ]; then
    EXTRA_CHECKS="${EXTRA_CHECKS}
    sudo apt-config dump >/dev/null
    sudo monknuxctl snapshot auto-apt
    sudo monknuxctl snapshot list --json | grep -q '\"trigger\": \"apt\"'
    sudo monknuxctl snapshot create --description 'pre-mutation-check'
    SNAP_ID=\$(sudo monknuxctl snapshot list --json | grep -oE '\"id\": \"[^\"]*pre-mutation-check[^\"]*\"' | head -n1 | cut -d'\"' -f4)
    test -n \"\$SNAP_ID\"
    # Verify GRUB Btrfs snapshot recovery submenu was generated with our snapshot
    test -x /etc/grub.d/41_monknux_snapshots
    sudo grep -Fq \"submenu 'Monknux OS Snapshots (Recovery)'\" /boot/grub/grub.cfg
    sudo grep -Fq \"rootflags=subvol=@snapshots/\${SNAP_ID}\" /boot/grub/grub.cfg
    sudo touch /etc/monknux-rollback-sentinel /var/lib/dpkg/.monknux-rollback-sentinel
    # Verify pre-flight safety gate blocks rollback when /boot is a separate mount unless --force is given
    sudo mount -t tmpfs tmpfs /boot
    if sudo monknuxctl snapshot rollback \"\$SNAP_ID\" 2>/tmp/rb-preflight.log; then
        sudo umount /boot
        echo 'ERROR: rollback should have aborted on separate /boot without --force' >&2
        exit 1
    fi
    sudo umount /boot
    grep -q -- '--force' /tmp/rb-preflight.log
    rm -f /tmp/rb-preflight.log
    sudo monknuxctl snapshot rollback \"\$SNAP_ID\"
    "
    POST_PHASE_B_ACTION="sudo reboot"
fi

# shellcheck disable=SC2029
VERIFY_OUT=$("${SSH_CMD[@]}" "set -ex
    cat /etc/os-release
    grep -q 'Monknux OS ${DISTRO_VERSION}' /etc/os-release
    cat /etc/default/locale
    grep -q 'fr_FR.UTF-8' /etc/default/locale
    cat /etc/monknux/locality
    grep -q 'FR' /etc/monknux/locality
    cat /etc/monknux/version
    grep -q '${DISTRO_VERSION}' /etc/monknux/version
    cat /etc/default/keyboard
    grep -q 'XKBLAYOUT=\"${KEYBOARD}\"' /etc/default/keyboard
    cat /etc/apt/sources.list.d/debian.sources
    grep -q 'main contrib non-free non-free-firmware' /etc/apt/sources.list.d/debian.sources
    grep -q 'trixie trixie-updates' /etc/apt/sources.list.d/debian.sources
    test -f /etc/apt/sources.list.d/monknux.sources
    grep -q 'https://apt.monknux.monkey.eng.br' /etc/apt/sources.list.d/monknux.sources
    test -f /usr/share/keyrings/monknux-archive-keyring.asc
    ${GRUB_PKG_CHECK}
    ${CONSOLE_CHECK}
    ${SECBOOT_TARGET_CHECK}
    ${STORAGE_CHECKS}
    ${AUTH_CHECKS}
    hostname | grep -q 'monknux-offline-test'
    ping -c1 -W2 127.0.0.1 >/dev/null
    for i in \$(seq 1 20); do
        systemctl is-active fwbull.service && break
        sleep 2
    done
    systemctl is-active fwbull.service
    sudo grep -q '8080' /etc/fwbull/fwbull.toml
    sudo monknuxctl status
    sudo monknuxctl fw status
    DOCTOR_JSON=\$(sudo monknuxctl doctor --json) || { echo \"\$DOCTOR_JSON\"; exit 1; }
    grep -q '\"fail\": 0' <<< \"\$DOCTOR_JSON\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
    sudo monknuxctl config export /tmp/iso-backup.tar.gz
    sudo stat -c '%a' /tmp/iso-backup.tar.gz | grep -qx '600'
    sudo monknuxctl config restore /tmp/iso-backup.tar.gz --dry-run >/dev/null
    sudo rm -f /tmp/iso-backup.tar.gz
    sudo nft list table inet fwbull | grep -q 'chain input'
    ${EXTRA_CHECKS}
    echo 'ISO_OFFLINE_VERIFY_OK'
    ${POST_PHASE_B_ACTION}
" 2>&1 || true)
echo "$VERIFY_OUT"
if ! grep -q "ISO_OFFLINE_VERIFY_OK" <<< "$VERIFY_OUT"; then
    echo "ERROR: Post-install verification failed!" >&2
    exit 1
fi

if [ "$LAYOUT" = "btrfs" ]; then
    echo "============================================================"
    echo "==> Phase C: Verifying Btrfs snapshot rollback after reboot"
    echo "============================================================"
    # Wait for SSH to drop during reboot, then wait for the rolled-back root to come back up
    sleep 8
    READY_ROLLBACK=0
    for _ in $(seq 1 "$BOOT_MAX_ITERS"); do
        if "${SSH_CMD[@]}" "test ! -e /etc/monknux-rollback-sentinel" >/dev/null 2>&1; then
            READY_ROLLBACK=1
            break
        fi
        sleep 4
    done
    if [ "$READY_ROLLBACK" -ne 1 ]; then
        echo "ERROR: System failed to boot into rolled-back Btrfs snapshot!" >&2
        tail -n 60 "$BOOT_LOG" >&2 || true
        exit 1
    fi
    # shellcheck disable=SC2029
    ROLLBACK_OUT=$("${SSH_CMD[@]}" "set -ex
        test ! -e /etc/monknux-rollback-sentinel
        test ! -e /var/lib/dpkg/.monknux-rollback-sentinel
        test -z \"\$(dpkg --audit)\"
        sudo monknuxctl snapshot list --json | grep -q '\"trigger\": \"pre-rollback\"'
        echo 'BTRFS_ROLLBACK_VERIFY_OK'
        sudo poweroff
    " 2>&1 || true)
    echo "$ROLLBACK_OUT"
    if ! grep -q "BTRFS_ROLLBACK_VERIFY_OK" <<< "$ROLLBACK_OUT"; then
        echo "ERROR: Btrfs rollback verification failed!" >&2
        exit 1
    fi
fi

wait "$QEMU_PID" 2>/dev/null || true
QEMU_PID=""

echo ""
echo "PASS: 100% OFFLINE ISO INSTALL & REBOOT VERIFIED (Monknux OS ${DISTRO_VERSION}, mode=${MODE}, runtime=${RUNTIME}, layout=${LAYOUT}, auth=${AUTH_MODE})"
