#!/usr/bin/env bash
set -euo pipefail

# Automated QEMU/KVM live in-place `apt-get upgrade` E2E test for Monknux OS.
# Boots a real `vps-secure` qcow2 image under systemd + nftables + fwbull + sshd,
# performs a signed APT upgrade from an attached offline ISO repository, and verifies:
#   1. `fwbull` (and `monknux-base` / `monknux-firewall`) upgrade cleanly with zero `dpkg --audit` errors
#   2. `fwbull` postinst validates `/etc/fwbull/fwbull.toml`, restarts `fwbull.service`, and keeps `inet fwbull` active
#   3. Operator customizations in `/etc/fwbull/fwbull.toml` are preserved untouched
#   4. Existing SSH session, a brand-new post-upgrade SSH login, AND post-reboot SSH login all succeed
#   5. `monknuxctl doctor --json` reports zero failed checks after upgrade and after reboot
#   6. A `monknuxctl fw profile --confirm` change that is still unconfirmed at reboot is undone at boot
#   7. `monknuxctl fw profile` keeps the operator's `filter_outbound` and outbound ports
#   8. ICMP redirects are off on every network interface after reboot
#   9. Inbound rules are loaded before the network starts, and replaced once by fwbull's own rules
#
# Usage:
#   tests/test-qemu-upgrade.sh <path-to-vps-secure.qcow2> [arch: amd64|arm64]

IMAGE="${1:?Usage: tests/test-qemu-upgrade.sh <vps-secure.qcow2> [arch: amd64|arm64]}"
ARCH="${2:-${ARCH:-amd64}}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"

if [ ! -f "$IMAGE" ]; then
    echo "ERROR: Image not found: ${IMAGE}" >&2
    exit 1
fi

if [ "$ARCH" = "amd64" ] && [[ "$IMAGE" == *aarch64* || "$IMAGE" == *arm64* ]]; then
    ARCH="arm64"
fi
case "$ARCH" in
    amd64|x86_64) ARCH="amd64"; RUST_TARGET="x86_64-unknown-linux-musl" ;;
    arm64|aarch64) ARCH="arm64"; RUST_TARGET="aarch64-unknown-linux-musl" ;;
    *) echo "ERROR: Unsupported arch '${ARCH}'" >&2; exit 1 ;;
esac

for cmd in qemu-img xorriso gpg dpkg-deb apt-ftparchive ssh ssh-keygen; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "ERROR: Required command not found: ${cmd}" >&2
        exit 1
    fi
done

MONKNUXCTL_BIN=""
for candidate in \
    "${ROOT_DIR}/out/bin/${ARCH}/monknuxctl" \
    "${ROOT_DIR}/target/${RUST_TARGET}/release/monknuxctl"; do
    if [ -x "$candidate" ]; then
        MONKNUXCTL_BIN="$candidate"
        break
    fi
done
if [ -z "$MONKNUXCTL_BIN" ]; then
    echo "ERROR: Compiled ${ARCH} monknuxctl binary not found. Run 'make ARCH=${ARCH} rust-bins' first." >&2
    exit 1
fi

mkdir -p "${ROOT_DIR}/tests/tmp"
TMP_DIR="$(mktemp -d "${ROOT_DIR}/tests/tmp/qemu-upgrade-XXXXXX")"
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

NEXT_VERSION="${DISTRO_VERSION}+qemu.upgrade"
echo "==> Building signed upgrade APT repository ISO (target: ${NEXT_VERSION}, arch: ${ARCH})"

# Stage minimal repo copy so build-debs.sh can stamp NEXT_VERSION without mutating workspace
mkdir -p "${TMP_DIR}/src" "${TMP_DIR}/bin" "${TMP_DIR}/debs/${ARCH}" "${TMP_DIR}/gnupg"
chmod 700 "${TMP_DIR}/gnupg"
cp -a "${ROOT_DIR}/build" "${ROOT_DIR}/packages" "${ROOT_DIR}/site" "${ROOT_DIR}/LICENSE" "${TMP_DIR}/src/"
[ -f "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" ] && cp -a "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" "${TMP_DIR}/src/"
printf '%s\n' "$NEXT_VERSION" > "${TMP_DIR}/src/VERSION"
cp "$MONKNUXCTL_BIN" "${TMP_DIR}/bin/monknuxctl"
chmod 0755 "${TMP_DIR}/bin/monknuxctl"

env \
    ARCH="$ARCH" \
    ROOT_DIR="${TMP_DIR}/src" \
    BIN_DIR="${TMP_DIR}/bin" \
    OUT_DIR="${TMP_DIR}/debs/${ARCH}" \
    bash "${TMP_DIR}/src/build/build-debs.sh" >/dev/null

# If a cached fwbull.deb exists, repack it with a higher Debian revision so live fwbull upgrade + postinst is exercised too.
FWBULL_UPGRADED_VER=""
FWBULL_SRC=""
if [ -f "${ROOT_DIR}/.cache/debs/${ARCH}/fwbull.deb" ]; then
    FWBULL_SRC="${ROOT_DIR}/.cache/debs/${ARCH}/fwbull.deb"
elif [ "$ARCH" = "amd64" ] && [ -f "${ROOT_DIR}/.cache/debs/fwbull.deb" ]; then
    FWBULL_SRC="${ROOT_DIR}/.cache/debs/fwbull.deb"
fi

if [ -n "$FWBULL_SRC" ]; then
    FWBULL_STAGE="${TMP_DIR}/fwbull-repack"
    mkdir -p "$FWBULL_STAGE"
    dpkg-deb -R "$FWBULL_SRC" "$FWBULL_STAGE"
    CUR_FW_VER="$(dpkg-deb -f "$FWBULL_SRC" Version)"
    FWBULL_UPGRADED_VER="${CUR_FW_VER}.qemu99"
    sed -i "s/^Version: .*/Version: ${FWBULL_UPGRADED_VER}/" "${FWBULL_STAGE}/DEBIAN/control"
    dpkg-deb --root-owner-group --build "$FWBULL_STAGE" "${TMP_DIR}/debs/${ARCH}/fwbull.deb" >/dev/null
    echo "--> Included upgraded fwbull package: ${CUR_FW_VER} -> ${FWBULL_UPGRADED_VER}"
fi

# Generate ephemeral Ed25519 signing key & build signed APT repo
gpg --homedir "${TMP_DIR}/gnupg" --batch --passphrase '' \
    --quick-generate-key "Monknux QEMU Upgrade Test <qemu-test@monknux.invalid>" ed25519 sign never >/dev/null 2>&1
gpg --homedir "${TMP_DIR}/gnupg" --batch --armor --export > "${TMP_DIR}/upgrade-pub.asc"

env \
    GNUPGHOME="${TMP_DIR}/gnupg" \
    DEBS_ROOT="${TMP_DIR}/debs" \
    REPO_DIR="${TMP_DIR}/apt-repo" \
    PUBKEY_SRC="${TMP_DIR}/upgrade-pub.asc" \
    SIGN_GPG=1 \
    bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null

xorriso -as mkisofs \
    -quiet \
    -output "${TMP_DIR}/upgrade-repo.iso" \
    -volid UPGRADEREPO \
    -joliet -rock \
    "${TMP_DIR}/apt-repo"

# Build cloud-init NoCloud seed ISO
ssh-keygen -t ed25519 -N "" -f "${TMP_DIR}/id_ed25519" -C "monknux-qemu-upgrade" >/dev/null
PUB_KEY="$(cat "${TMP_DIR}/id_ed25519.pub")"

mkdir -p "${TMP_DIR}/seed"
cat > "${TMP_DIR}/seed/meta-data" <<'EOF'
instance-id: monknux-qemu-upgrade-001
local-hostname: monknux-upgrade-test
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

OVERLAY="${TMP_DIR}/disk.qcow2"
SERIAL_LOG="${TMP_DIR}/serial.log"
SSH_PORT=22229
qemu-img create -f qcow2 -F qcow2 -b "$(realpath "$IMAGE")" "$OVERLAY" >/dev/null

HOST_ARCH="$(uname -m)"
# Start and quit QEMU with KVM: fails if another hypervisor is holding the CPU extensions
kvm_works() {
    printf '%s\n' '{"execute":"qmp_capabilities"}' '{"execute":"quit"}' \
        | timeout 5 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio >/dev/null 2>&1
}
MAX_ITERS=75
QEMU_BIN="qemu-system-x86_64"
QEMU_ARGS=()

if [ "$ARCH" = "arm64" ]; then
    QEMU_BIN="qemu-system-aarch64"
    AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.fd"
    AAVMF_VARS="/usr/share/AAVMF/AAVMF_VARS.fd"
    cp "$AAVMF_VARS" "${TMP_DIR}/vars.fd"
    QEMU_ARGS=(
        -machine virt
        -m 1536
        -smp 2
        -nographic
        -serial "file:${SERIAL_LOG}"
        -monitor none
        -device "virtio-scsi-pci,id=scsi0"
        -drive "file=${OVERLAY},if=virtio,format=qcow2"
        -drive "if=none,id=seed0,file=${TMP_DIR}/seed.iso,media=cdrom,readonly=on"
        -device "scsi-cd,drive=seed0,bus=scsi0.0"
        -drive "if=none,id=repo0,file=${TMP_DIR}/upgrade-repo.iso,media=cdrom,readonly=on"
        -device "scsi-cd,drive=repo0,bus=scsi0.0"
        -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
        -device "virtio-net-pci,netdev=net0,romfile="
        -drive "if=pflash,format=raw,readonly=on,file=${AAVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/vars.fd"
    )
    if [ "$HOST_ARCH" = "aarch64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
        QEMU_ARGS+=(-enable-kvm -cpu host)
    else
        QEMU_ARGS+=(-accel tcg -cpu cortex-a72)
        MAX_ITERS=160
    fi
else
    OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
    OVMF_VARS="/usr/share/OVMF/OVMF_VARS_4M.fd"
    if [ ! -f "$OVMF_CODE" ]; then
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
        OVMF_VARS="/usr/share/OVMF/OVMF_VARS.fd"
    fi
    cp "$OVMF_VARS" "${TMP_DIR}/vars.fd"
    QEMU_ARGS=(
        -machine q35
        -m 1536
        -smp 2
        -nographic
        -serial "file:${SERIAL_LOG}"
        -monitor none
        -drive "file=${OVERLAY},if=virtio,format=qcow2"
        -drive "file=${TMP_DIR}/seed.iso,media=cdrom,readonly=on"
        -drive "file=${TMP_DIR}/upgrade-repo.iso,media=cdrom,readonly=on"
        -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
        -device "virtio-net-pci,netdev=net0,romfile="
        -drive "if=pflash,format=raw,unit=0,readonly=on,file=${OVMF_CODE}"
        -drive "if=pflash,format=raw,unit=1,file=${TMP_DIR}/vars.fd"
    )
    if [ "$HOST_ARCH" = "x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ] && kvm_works; then
        QEMU_ARGS+=(-enable-kvm -cpu host)
    else
        echo "--> Notice: KVM unavailable/busy, falling back to TCG software emulation"
        QEMU_ARGS+=(-accel tcg -cpu max)
        MAX_ITERS=140
    fi
fi

SSH_OPTS=(
    -i "${TMP_DIR}/id_ed25519"
    -o StrictHostKeyChecking=no
    -o UserKnownHostsFile=/dev/null
    -o ConnectTimeout=10
    -o BatchMode=yes
    -p "$SSH_PORT"
    monknux@127.0.0.1
)

wait_for_ssh() {
    local label="$1"
    local prev_boot_id="${2:-}"
    echo "--> Waiting for SSH (${label}) on 127.0.0.1:${SSH_PORT}..."
    for _ in $(seq 1 "$MAX_ITERS"); do
        if ! kill -0 "$QEMU_PID" 2>/dev/null; then
            echo "ERROR: QEMU exited prematurely (${label}). Serial log tail:" >&2
            tail -n 50 "$SERIAL_LOG" >&2 || true
            return 1
        fi
        local boot_id
        boot_id="$(timeout 20 ssh "${SSH_OPTS[@]}" "cat /proc/sys/kernel/random/boot_id" 2>/dev/null || true)"
        if [ -n "$boot_id" ] && [ "$boot_id" != "$prev_boot_id" ]; then
            return 0
        fi
        sleep 4
    done
    echo "ERROR: Timed out waiting for SSH (${label}). Serial log tail:" >&2
    tail -n 60 "$SERIAL_LOG" >&2 || true
    return 1
}

# sshd accepts connections before fwbull loads its own rules at boot. Until then the early table
# filters inbound traffic. Wait for the final state: fwbull's table loaded, early table removed.
wait_for_firewall_rules() {
    echo "--> Waiting for fwbull to load its rules..."
    for _ in $(seq 1 20); do
        if timeout 20 ssh "${SSH_OPTS[@]}" "sudo nft list table inet fwbull | grep 'chain input' && ! sudo nft list table inet monknux_early" >/dev/null 2>&1; then
            return 0
        fi
        sleep 2
    done
    echo "ERROR: fwbull rules were not loaded after boot. Serial log tail:" >&2
    tail -n 60 "$SERIAL_LOG" >&2 || true
    return 1
}

echo "==> Booting ${IMAGE} in QEMU for live upgrade test..."
"$QEMU_BIN" "${QEMU_ARGS[@]}" &
QEMU_PID=$!

wait_for_ssh "initial boot"

echo "==> Phase 1: Running live signed apt-get upgrade over SSH (verifying fwbull + SSH stay active)"
FWBULL_CHECK=""
if [ -n "$FWBULL_UPGRADED_VER" ]; then
    FWBULL_CHECK="test \"\$(dpkg-query -W -f='\${Version}' fwbull)\" = '${FWBULL_UPGRADED_VER}'"
fi

# shellcheck disable=SC2029
PHASE1_OUT=$(ssh "${SSH_OPTS[@]}" "set -ex
    sudo cloud-init status --wait || true
    systemctl is-active ssh
    for i in \$(seq 1 20); do systemctl is-active fwbull.service && break; sleep 2; done
    systemctl is-active fwbull.service
    sudo nft list table inet fwbull | grep -q 'chain input'

    # Add operator customization to fwbull.toml that MUST survive the upgrade
    sudo sh -c 'printf \"\n# monknux-qemu-upgrade-operator-marker\n\" >> /etc/fwbull/fwbull.toml'
    sudo /usr/sbin/fwbull dry-run >/dev/null

    # Mount the offline signed upgrade APT repository ISO
    sudo mkdir -p /mnt/upgrade-repo
    sudo mount -o ro /dev/disk/by-label/UPGRADEREPO /mnt/upgrade-repo
    sudo tee /etc/apt/sources.list.d/monknux-qemu-upgrade.sources >/dev/null <<'EOF'
Types: deb
URIs: file:///mnt/upgrade-repo
Suites: trixie
Components: main
Signed-By: /mnt/upgrade-repo/monknux-archive-keyring.asc
EOF

    # Upgrade ONLY against the offline signed repo (deterministic, no internet needed)
    sudo apt-get \
        -o Dir::Etc::sourcelist=/dev/null \
        -o Dir::Etc::sourceparts=/etc/apt/sources.list.d \
        -o Acquire::http::Timeout=5 \
        update -o Dir::Etc::sourceparts=/dev/null || true
    sudo mkdir -p /tmp/upgrade-sources
    sudo cp /etc/apt/sources.list.d/monknux-qemu-upgrade.sources /tmp/upgrade-sources/
    sudo apt-get \
        -o Dir::Etc::sourcelist=/dev/null \
        -o Dir::Etc::sourceparts=/tmp/upgrade-sources \
        update
    sudo DEBIAN_FRONTEND=noninteractive apt-get \
        -o Dir::Etc::sourcelist=/dev/null \
        -o Dir::Etc::sourceparts=/tmp/upgrade-sources \
        upgrade -y -o Dpkg::Options::='--force-confold'

    # Clean up temporary upgrade repo source before reboot
    sudo rm -rf /tmp/upgrade-sources /etc/apt/sources.list.d/monknux-qemu-upgrade.sources
    sudo umount /mnt/upgrade-repo

    # Verify versions, dpkg cleanliness, fwbull active + nftables loaded, SSH active, and marker intact
    test \"\$(dpkg-query -W -f='\${Version}' monknux-base)\" = '${NEXT_VERSION}'
    test \"\$(dpkg-query -W -f='\${Version}' monknux-firewall)\" = '${NEXT_VERSION}'
    ${FWBULL_CHECK}
    test -z \"\$(dpkg --audit)\"
    # Upgraded servers can turn ICMP redirects off on interfaces already in use without a reboot
    sudo sysctl --system >/dev/null
    for f in /proc/sys/net/ipv4/conf/*/send_redirects; do test \"\$(cat \"\$f\")\" = 0; done
    grep -Fq '${NEXT_VERSION}' /etc/os-release
    sudo grep -Fq '# monknux-qemu-upgrade-operator-marker' /etc/fwbull/fwbull.toml
    systemctl is-active fwbull.service
    sudo nft list table inet fwbull | grep -q 'chain input'
    systemctl is-active ssh
    sudo sshd -t
    DOCTOR_JSON=\"\$(sudo monknuxctl doctor --json)\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
    grep -q '\"fail\": 0' <<< \"\$DOCTOR_JSON\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
    echo 'QEMU_UPGRADE_PHASE1_OK'
" 2>&1 || true)
echo "$PHASE1_OUT"
if ! grep -q "QEMU_UPGRADE_PHASE1_OK" <<< "$PHASE1_OUT"; then
    echo "ERROR: Phase 1 live QEMU upgrade failed!" >&2
    exit 1
fi

echo "==> Phase 2: Opening fresh SSH session post-upgrade and rebooting with an unconfirmed firewall change"
# Proves newly initiated SSH connections pass through the restarted fwbull ruleset
PHASE2_OUT=$(ssh "${SSH_OPTS[@]}" 'set -e
    systemctl is-active fwbull.service
    systemctl is-active ssh

    # Operator turns outbound filtering on with one extra port
    sudo sed -i -e "s/^filter_outbound = .*/filter_outbound = true/" \
        -e "s/^tcp_out = .*/tcp_out = [22, 53, 80, 443, 5432]/" /etc/fwbull/fwbull.toml
    sudo monknuxctl fw reload
    sudo sha256sum /etc/fwbull/fwbull.toml | sudo tee /root/fwbull-before.sha256

    # Apply another profile and leave it unconfirmed
    sudo sh -c "setsid monknuxctl fw profile bastion --confirm 600 </dev/null >/root/confirm.log 2>&1 &"
    for i in $(seq 1 20); do sudo grep -q "ANTI-LOCKOUT TIMER ACTIVE" /root/confirm.log && break; sleep 1; done
    sudo cat /root/confirm.log
    sudo grep -q "ANTI-LOCKOUT TIMER ACTIVE" /root/confirm.log
    sudo grep -Fqx "# monknux-profile: bastion" /etc/fwbull/fwbull.toml
    sudo grep -Fqx "filter_outbound = true" /etc/fwbull/fwbull.toml
    sudo grep -Fqx "tcp_out = [22, 53, 80, 443, 5432]" /etc/fwbull/fwbull.toml
    sudo test -f /var/lib/monknux/fw-confirm/pending.json

    # Restarting fwbull in the same boot must not undo a change whose timer is still running
    sudo systemctl restart fwbull.service
    sudo grep -Fqx "# monknux-profile: bastion" /etc/fwbull/fwbull.toml
    sudo test -f /var/lib/monknux/fw-confirm/pending.json

    # The upgrade itself must not leave the early table behind
    for i in $(seq 1 20); do sudo nft list table inet monknux_early >/dev/null 2>&1 || break; sleep 1; done
    if sudo nft list table inet monknux_early; then exit 1; fi

    # At the next boot, record the rules in force when sshd is up and fwbull has not started yet
    sudo tee /etc/systemd/system/early-rules-probe.service >/dev/null <<EOF
[Unit]
After=ssh.service network.target
Before=fwbull.service
[Service]
Type=oneshot
ExecStart=/bin/sh -c "nft list ruleset > /root/early-rules.txt"
[Install]
WantedBy=multi-user.target
EOF
    sudo systemctl enable early-rules-probe.service

    echo "PRE_BOOT_ID=$(cat /proc/sys/kernel/random/boot_id)"
    echo QEMU_UPGRADE_FRESH_SSH_OK
    sudo reboot
' 2>&1 || true)
echo "$PHASE2_OUT"
if ! grep -q "QEMU_UPGRADE_FRESH_SSH_OK" <<< "$PHASE2_OUT"; then
    echo "ERROR: Phase 2 fresh SSH login post-upgrade failed!" >&2
    exit 1
fi
PRE_BOOT_ID="$(awk -F= '/^PRE_BOOT_ID=/{print $2; exit}' <<< "$PHASE2_OUT" | tr -d '\r')"

sleep 8
wait_for_ssh "post-reboot" "$PRE_BOOT_ID"
wait_for_firewall_rules

echo "==> Phase 3: Verifying fwbull, SSH, and doctor posture after full reboot"
# shellcheck disable=SC2029
PHASE3_OUT=$(ssh "${SSH_OPTS[@]}" "set -ex
    grep -Fq '${NEXT_VERSION}' /etc/os-release
    systemctl is-active ssh
    for i in \$(seq 1 20); do systemctl is-active fwbull.service && break; sleep 2; done
    systemctl is-active fwbull.service
    sudo nft list table inet fwbull | grep -q 'chain input'
    sudo grep -Fq '# monknux-qemu-upgrade-operator-marker' /etc/fwbull/fwbull.toml

    # The unconfirmed profile was undone before fwbull loaded its rules
    sudo journalctl -b -u monknux-fw-rollback.service --no-pager
    sudo sha256sum -c /root/fwbull-before.sha256
    sudo test ! -e /var/lib/monknux/fw-confirm/pending.json
    sudo journalctl -b -u monknux-fw-rollback.service --no-pager | grep -q 'previous configuration restored'
    ROLLBACK_DONE=\"\$(systemctl show -P ExecMainExitTimestampMonotonic monknux-fw-rollback.service)\"
    FWBULL_START=\"\$(systemctl show -P ExecMainStartTimestampMonotonic fwbull.service)\"
    test \"\$ROLLBACK_DONE\" -gt 0
    test \"\$ROLLBACK_DONE\" -lt \"\$FWBULL_START\"
    test \"\$(sudo nft list table inet fwbull | grep -c 5432)\" -gt 0

    # Inbound rules were in force before any interface was configured, and while only sshd was up
    systemctl status --no-pager monknux-fw-early.service monknux-fw-early-release.service || true
    sudo cat /root/early-rules.txt
    sudo grep -q 'table inet monknux_early' /root/early-rules.txt
    sudo grep -q 'hook input .*policy drop' /root/early-rules.txt
    sudo grep -q 'udp sport 547 udp dport 546 accept' /root/early-rules.txt
    if sudo grep -Eq 'table inet fwbull|hook output' /root/early-rules.txt; then exit 1; fi
    EARLY_DONE=\"\$(systemctl show -P ExecMainExitTimestampMonotonic monknux-fw-early.service)\"
    NETWORK_START=\"\$(systemctl show -P ExecMainStartTimestampMonotonic systemd-networkd.service)\"
    test \"\$EARLY_DONE\" -gt 0
    test \"\$EARLY_DONE\" -lt \"\$NETWORK_START\"
    test \"\$ROLLBACK_DONE\" -lt \"\$EARLY_DONE\"
    # fwbull took over with a single copy of each rule, and systemd found no ordering cycle
    if sudo nft list table inet monknux_early; then exit 1; fi
    test \"\$(sudo nft list chain inet fwbull input | grep -c 'ct state invalid drop')\" = 1
    if sudo journalctl -b --no-pager | grep -i 'ordering cycle'; then exit 1; fi

    # ICMP redirects are off on every interface
    for f in /proc/sys/net/ipv4/conf/*/send_redirects; do test \"\$(cat \"\$f\")\" = 0; done

    DOCTOR_JSON=\"\$(sudo monknuxctl doctor --json)\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
    grep -q '\"fail\": 0' <<< \"\$DOCTOR_JSON\" || { echo \"\$DOCTOR_JSON\"; exit 1; }
    echo 'QEMU_UPGRADE_REBOOT_OK'
    sudo poweroff
" 2>&1 || true)
echo "$PHASE3_OUT"
if ! grep -q "QEMU_UPGRADE_REBOOT_OK" <<< "$PHASE3_OUT"; then
    echo "ERROR: Phase 3 post-reboot verification failed!" >&2
    exit 1
fi

for _ in $(seq 1 20); do
    kill -0 "$QEMU_PID" 2>/dev/null || break
    sleep 1
done
wait "$QEMU_PID" 2>/dev/null || true
QEMU_PID=""

echo ""
echo "PASS: QEMU live upgrade E2E verified (fwbull + SSH active across upgrade & reboot, unconfirmed firewall change undone, inbound rules loaded before the network)"
