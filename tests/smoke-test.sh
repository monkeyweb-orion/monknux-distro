#!/usr/bin/env bash
set -euo pipefail

# QEMU does not exit when its input ends, so it must be told to quit
kvm_works() {
    printf '{"execute":"qmp_capabilities"}\n{"execute":"quit"}\n' \
        | timeout 5 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio >/dev/null 2>&1
}

# Automated QEMU/KVM smoke test for Monknux OS VPS images (x86_64 BIOS+UEFI, arm64 UEFI).
# Usage: tests/smoke-test.sh <path-to-qcow2> [flavor: base|secure|docker|podman] [arch: amd64|arm64]

IMAGE="${1:?Usage: tests/smoke-test.sh <qcow2> [flavor] [arch]}"
FLAVOR="${2:-base}"
ARCH="${3:-${ARCH:-amd64}}"

if [ ! -f "$IMAGE" ]; then
    echo "ERROR: Image not found: ${IMAGE}" >&2
    exit 1
fi

if [ "$ARCH" = "amd64" ] && [[ "$IMAGE" == *aarch64* || "$IMAGE" == *arm64* ]]; then
    ARCH="arm64"
fi
case "$ARCH" in
    amd64|x86_64) ARCH="amd64" ;;
    arm64|aarch64) ARCH="arm64" ;;
    *) echo "ERROR: Unsupported arch '${ARCH}'" >&2; exit 1 ;;
esac

mkdir -p "${PWD}/tests/tmp"
TMP_DIR=$(mktemp -d "${PWD}/tests/tmp/smoke-XXXXXX")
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

ssh-keygen -t ed25519 -N "" -f "${TMP_DIR}/id_ed25519" -C "monknux-smoke-test" >/dev/null
PUB_KEY=$(cat "${TMP_DIR}/id_ed25519.pub")

mkdir -p "${TMP_DIR}/seed"
cat > "${TMP_DIR}/seed/meta-data" <<EOF
instance-id: monknux-smoke-001
local-hostname: monknux-test
EOF

cat > "${TMP_DIR}/seed/user-data" <<EOF
#cloud-config
users:
  - default
  - name: monknux
    sudo: ALL=(ALL) NOPASSWD:ALL
    groups: [adm, sudo, systemd-journal]
    shell: /bin/bash
    ssh_authorized_keys:
      - ${PUB_KEY}
EOF

xorriso -as mkisofs \
    -quiet \
    -output "${TMP_DIR}/seed.iso" \
    -volid cidata \
    -joliet -rock \
    "${TMP_DIR}/seed"

run_mode_test() {
    local mode="$1"
    local ssh_port="$2"
    local overlay="${TMP_DIR}/disk-${mode}.qcow2"
    local serial_log="${TMP_DIR}/serial-${mode}.log"

    echo ""
    echo "============================================================"
    echo "==> Smoke testing ${IMAGE} (flavor=${FLAVOR}, mode=${mode})"
    echo "============================================================"

    qemu-img create -f qcow2 -F qcow2 -b "$(realpath "$IMAGE")" "$overlay" >/dev/null

    local qemu_bin="qemu-system-x86_64"
    local host_arch
    host_arch="$(uname -m)"
    local max_iters=60
    local qemu_args=()
    local secboot_active=0
    local secboot_pref="${SECBOOT:-auto}"

    if [ "$ARCH" = "arm64" ]; then
        qemu_bin="qemu-system-aarch64"
        qemu_args=(
            -machine virt
            -m 1536
            -smp 2
            -nographic
            -serial "file:${serial_log}"
            -monitor none
            -device "virtio-scsi-pci,id=scsi0"
            -drive "file=${overlay},if=virtio,format=qcow2"
            -drive "if=none,id=seed0,file=${TMP_DIR}/seed.iso,media=cdrom,readonly=on"
            -device "scsi-cd,drive=seed0,bus=scsi0.0"
            -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${ssh_port}-:22"
            -device "virtio-net-pci,netdev=net0,romfile="
        )
        if [ "$host_arch" = "aarch64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
            qemu_args+=(-enable-kvm -cpu host)
        else
            echo "--> Notice: Running arm64 under TCG software emulation"
            qemu_args+=(-accel tcg -cpu cortex-a72)
            max_iters=150
        fi
        local aavmf_code="/usr/share/AAVMF/AAVMF_CODE.fd"
        local aavmf_vars_src="/usr/share/AAVMF/AAVMF_VARS.fd"
        if [ "$secboot_pref" != "0" ] && [ -f /usr/share/AAVMF/AAVMF_CODE.ms.fd ] && [ -f /usr/share/AAVMF/AAVMF_VARS.ms.fd ]; then
            aavmf_code="/usr/share/AAVMF/AAVMF_CODE.ms.fd"
            aavmf_vars_src="/usr/share/AAVMF/AAVMF_VARS.ms.fd"
            secboot_active=1
            echo "--> UEFI Secure Boot enabled (AAVMF_CODE.ms.fd)"
        fi
        cp "$aavmf_vars_src" "${TMP_DIR}/aavmf-vars-${mode}.fd"
        qemu_args+=(
            -drive "if=pflash,format=raw,readonly=on,file=${aavmf_code}"
            -drive "if=pflash,format=raw,file=${TMP_DIR}/aavmf-vars-${mode}.fd"
        )
    else
        local machine_arg="q35"
        local ovmf_code="/usr/share/OVMF/OVMF_CODE_4M.fd"
        local ovmf_vars_src="/usr/share/OVMF/OVMF_VARS_4M.fd"
        if [ "$mode" = "uefi" ]; then
            if [ "$secboot_pref" != "0" ] && [ -f /usr/share/OVMF/OVMF_CODE_4M.ms.fd ] && [ -f /usr/share/OVMF/OVMF_VARS_4M.ms.fd ]; then
                machine_arg="q35,smm=on"
                ovmf_code="/usr/share/OVMF/OVMF_CODE_4M.ms.fd"
                ovmf_vars_src="/usr/share/OVMF/OVMF_VARS_4M.ms.fd"
                secboot_active=1
                echo "--> UEFI Secure Boot enabled (OVMF_CODE_4M.ms.fd)"
            elif [ ! -f "$ovmf_code" ]; then
                ovmf_code="/usr/share/OVMF/OVMF_CODE.fd"
                ovmf_vars_src="/usr/share/OVMF/OVMF_VARS.fd"
            fi
        fi

        qemu_args=(
            -machine "$machine_arg"
            -m 1536
            -smp 2
            -nographic
            -serial "file:${serial_log}"
            -monitor none
            -drive "file=${overlay},if=virtio,format=qcow2"
            -drive "file=${TMP_DIR}/seed.iso,media=cdrom,readonly=on"
            -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${ssh_port}-:22"
            -device "virtio-net-pci,netdev=net0,romfile="
        )

        if [ "$host_arch" = "x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ] && kvm_works; then
            qemu_args+=(-enable-kvm -cpu host)
        else
            echo "--> Notice: KVM unavailable/busy, falling back to TCG software emulation"
            qemu_args+=(-accel tcg -cpu max)
            max_iters=120
        fi

        if [ "$mode" = "uefi" ]; then
            cp "$ovmf_vars_src" "${TMP_DIR}/ovmf-vars-${mode}.fd"
            if [ "$secboot_active" -eq 1 ]; then
                qemu_args+=(-global "driver=cfi.pflash01,property=secure,value=on")
            fi
            qemu_args+=(
                -drive "if=pflash,format=raw,unit=0,readonly=on,file=${ovmf_code}"
                -drive "if=pflash,format=raw,unit=1,file=${TMP_DIR}/ovmf-vars-${mode}.fd"
            )
        fi
    fi

    "$qemu_bin" "${qemu_args[@]}" &
    QEMU_PID=$!

    local ssh_opts=(
        -i "${TMP_DIR}/id_ed25519"
        -o StrictHostKeyChecking=no
        -o UserKnownHostsFile=/dev/null
        -o ConnectTimeout=10
        -o BatchMode=yes
        -p "$ssh_port"
        monknux@127.0.0.1
    )

    echo "--> Waiting for SSH on 127.0.0.1:${ssh_port}..."
    local ready=0
    for _ in $(seq 1 "$max_iters"); do
        if ! kill -0 "$QEMU_PID" 2>/dev/null; then
            echo "ERROR: QEMU exited prematurely. Serial log tail:" >&2
            tail -n 40 "$serial_log" >&2 || true
            return 1
        fi
        if ssh "${ssh_opts[@]}" "echo ok" >/dev/null 2>&1; then
            ready=1
            break
        fi
        sleep 4
    done

    if [ "$ready" -ne 1 ]; then
        echo "ERROR: Timed out waiting for SSH (${mode}). Serial log tail:" >&2
        tail -n 60 "$serial_log" >&2 || true
        return 1
    fi

    echo "--> SSH connected! Running system assertions..."
    local extra_checks=""
    if [ "$secboot_active" -eq 1 ]; then
        extra_checks+="
        echo '--> Verifying UEFI Secure Boot is active...'
        sudo test -d /sys/firmware/efi
        sudo od -An -t u1 /sys/firmware/efi/efivars/SecureBoot-* | awk '{print \$NF}' | grep -qx 1
        "
    fi
    if [ "$ARCH" = "amd64" ]; then
        extra_checks+="
        echo '--> Verifying grub-cloud-amd64 enable flag, ESP dir & dpkg-reconfigure...'
        test -e /etc/grub.d/enable_cloud
        sudo test -d /boot/efi/EFI/debian
        sudo test -f /boot/efi/EFI/debian/grub.cfg
        dpkg-query -W -f='\${Status}\n' grub-cloud-amd64 | grep -q 'install ok installed'
        RECONF_OUT=\$(sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure grub-cloud-amd64 2>&1)
        echo \"\$RECONF_OUT\"
        if echo \"\$RECONF_OUT\" | grep -q 'Skipping installation without enable flag'; then
            echo 'ERROR: grub-cloud-amd64 skipped installation!' >&2
            exit 1
        fi
        sudo test -f /boot/efi/EFI/debian/grub.cfg
        sudo test -f /boot/efi/EFI/BOOT/BOOTX64.EFI
        "
    else
        extra_checks+="
        echo '--> Verifying grub-efi-arm64 package, ESP dir & dpkg-reconfigure...'
        sudo test -d /boot/efi/EFI/debian
        sudo test -f /boot/efi/EFI/debian/grub.cfg
        dpkg-query -W -f='\${Status}\n' grub-efi-arm64 | grep -q 'install ok installed'
        sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure grub-efi-arm64
        sudo test -f /boot/efi/EFI/debian/grub.cfg
        sudo test -f /boot/efi/EFI/BOOT/BOOTAA64.EFI
        "
    fi
    extra_checks+="
    echo '--> Verifying GRUB menu branding...'
    sudo grep -Fq \"menuentry 'Monknux GNU/Linux'\" /boot/grub/grub.cfg
    sudo grep -Fxq 'set menu_color_highlight=black/cyan' /boot/grub/grub.cfg
    if sudo grep -Fq 'Debian GNU/Linux' /boot/grub/grub.cfg; then
        echo 'ERROR: GRUB menu still shows Debian GNU/Linux' >&2
        exit 1
    fi
    echo '--> Verifying signed Monknux APT repository client config & keyring...'
    test -f /etc/apt/sources.list.d/monknux.sources
    grep -q 'https://apt.monknux.monkey.eng.br' /etc/apt/sources.list.d/monknux.sources
    test -f /usr/share/keyrings/monknux-archive-keyring.asc
    echo '--> Verifying console login branding...'
    grep -Fq 'PRETTY_NAME' /etc/issue
    grep -q '^Monknux OS is based on Debian' /etc/motd
    echo '--> Verifying ping without root...'
    ping -c1 -W2 127.0.0.1 >/dev/null
    echo '--> Verifying monknuxctl status & config backup/restore dry-run...'
    monknuxctl status --json | grep -q '\"version\"'
    sudo monknuxctl config export /tmp/smoke-backup.tar.gz
    sudo stat -c '%a' /tmp/smoke-backup.tar.gz | grep -qx '600'
    sudo monknuxctl config restore /tmp/smoke-backup.tar.gz --dry-run >/dev/null
    sudo rm -f /tmp/smoke-backup.tar.gz
    echo '--> Verifying commands of optional packages that are not installed...'
    for tool in harden backup tunnel; do
        status=0
        message=\$(monknuxctl \$tool status 2>&1) || status=\$?
        test \$status -eq 127
        echo \"\$message\" | grep -Fq \"sudo apt install monknux-\$tool\"
    done
    echo '--> Verifying doctor checks added by a package...'
    sudo install -d /usr/libexec/monknux/doctor.d
    echo '{\"schema_version\":1,\"checks\":[{\"id\":\"sample\",\"status\":\"ok\",\"message\":\"works\"}]}' > /tmp/smoke-checks.json
    printf '#!/bin/sh\nexec cat /tmp/smoke-checks.json\n' | sudo tee /usr/libexec/monknux/doctor.d/smoke >/dev/null
    sudo chmod 755 /usr/libexec/monknux/doctor.d/smoke
    DOCTOR_EXTRA=\$(sudo monknuxctl doctor --json) || true
    sudo rm /usr/libexec/monknux/doctor.d/smoke /tmp/smoke-checks.json
    sudo rmdir /usr/libexec/monknux/doctor.d
    grep -Fq '\"id\": \"smoke.sample\"' <<< \"\$DOCTOR_EXTRA\" || { echo \"\$DOCTOR_EXTRA\"; exit 1; }
    "
    if [ "$FLAVOR" = "secure" ] || [ "$FLAVOR" = "docker" ] || [ "$FLAVOR" = "podman" ]; then
        extra_checks+="
        echo '--> Verifying Monknux OS fwbull firewall, LFD & doctor posture...'
        systemctl is-active fwbull.service
        sudo nft list table inet fwbull | grep -q 'chain input'
        sudo monknuxctl fw status
        DOCTOR_JSON=\$(sudo monknuxctl doctor --json) || { echo \"\$DOCTOR_JSON\"; exit 1; }
        grep -q '\"fail\": 0' <<< \"\$DOCTOR_JSON\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
        "
    fi
    if [ "$FLAVOR" = "docker" ]; then
        extra_checks+="
        echo '--> Verifying Docker + fwbull coexistence...'
        for i in \$(seq 1 20); do systemctl is-active docker && break; sleep 2; done
        systemctl is-active docker
        sudo docker version --format '{{.Server.Version}}'
        sudo monknuxctl fw reload
        sudo nft list table inet fwbull | grep -q 'chain input'
        sudo docker info --format '{{.LoggingDriver}}' | grep -q 'json-file'
        "
    fi
    if [ "$FLAVOR" = "podman" ]; then
        extra_checks+="
        echo '--> Verifying Podman...'
        podman --version
        sudo monknuxctl status
        "
    fi

    local assert_out
    # shellcheck disable=SC2029
    assert_out=$(ssh "${ssh_opts[@]}" "set -e
        grep -q 'Monknux OS' /etc/os-release
        echo 'OS:' \$(grep '^PRETTY_NAME=' /etc/os-release)
        echo 'Kernel:' \$(uname -r)
        echo 'Hostname:' \$(hostname)
        sudo cloud-init status --wait || true
        systemctl is-active ssh
        systemctl is-active systemd-networkd
        systemctl is-active systemd-resolved
        ${extra_checks}
        echo 'SMOKE_ASSERTIONS_OK'
        sudo poweroff
    " 2>&1 || true)
    echo "$assert_out"
    if ! grep -q "SMOKE_ASSERTIONS_OK" <<< "$assert_out"; then
        echo "ERROR: Smoke test assertions did not complete (${FLAVOR}, ${mode})" >&2
        return 1
    fi
    for _ in $(seq 1 20); do
        kill -0 "$QEMU_PID" 2>/dev/null || break
        sleep 1
    done
    if kill -0 "$QEMU_PID" 2>/dev/null; then
        kill "$QEMU_PID" 2>/dev/null || true
    fi
    wait "$QEMU_PID" 2>/dev/null || true
    QEMU_PID=""
    echo "PASS: ${FLAVOR} (${mode})"
}

if [ "$ARCH" = "arm64" ]; then
    run_mode_test "uefi" 22223
else
    run_mode_test "bios" 22221
    run_mode_test "uefi" 22222
fi

echo ""
echo "ALL SMOKE TESTS PASSED FOR ${IMAGE} (${FLAVOR}, ${ARCH})"
