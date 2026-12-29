#!/usr/bin/env bash
set -euo pipefail

# Active QEMU/KVM Security & Penetration Verification Suite for Monknux OS images.
# Boots a real Monknux OS .qcow2 image under UEFI Secure Boot and verifies:
#   1. UEFI Secure Boot active enforcement (OVMF_CODE_4M.ms.fd / AAVMF_CODE.ms.fd)
#   2. External SSH negative tests (password auth rejected for user & root; publickey-only advertised)
#   3. Active external firewall blocking test (listener on blocked port 18888 reachable locally,
#      blocked externally by fwbull/nftables; positive control on SSH port 22)
#   4. Docker anti-bypass & daemon hardening checks (when flavor=docker)
#   5. Account & credential hygiene (zero empty/unlocked /etc/shadow passwords, SSH host key perms)
#   6. Strict non-loopback listening port allowlist (only SSH :22 & DHCP :68)
#   7. Sensitive file permissions, zero world-writable system files, and SUID binary allowlist
#   8. Live kernel sysctl (14 controls), AppArmor LSM, and `monknuxctl doctor --json` (fail == 0)
#
# Usage:
#   tests/test-image-security.sh <path-to-qcow2> [flavor: secure|docker|podman] [arch: amd64|arm64]

IMAGE="${1:?Usage: tests/test-image-security.sh <qcow2> [flavor: secure|docker|podman] [arch: amd64|arm64]}"
FLAVOR="${2:-secure}"
ARCH="${3:-${ARCH:-amd64}}"

if [ ! -f "$IMAGE" ]; then
    echo "ERROR: Image not found: ${IMAGE}" >&2
    exit 1
fi

if [ "$FLAVOR" = "base" ]; then
    echo "ERROR: test-image-security.sh targets hardened flavors (secure|docker|podman); 'base' omits fwbull and SSH hardening." >&2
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

for cmd in qemu-img xorriso ssh ssh-keygen python3; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "ERROR: Required command not found: ${cmd}" >&2
        exit 1
    fi
done

mkdir -p "${PWD}/tests/tmp"
TMP_DIR="$(mktemp -d "${PWD}/tests/tmp/sec-test-XXXXXX")"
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

ssh-keygen -t ed25519 -N "" -f "${TMP_DIR}/id_ed25519" -C "monknux-sec-test" >/dev/null
PUB_KEY="$(cat "${TMP_DIR}/id_ed25519.pub")"

mkdir -p "${TMP_DIR}/seed"
cat > "${TMP_DIR}/seed/meta-data" <<'EOF'
instance-id: monknux-sec-001
local-hostname: monknux-sec-audit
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
SSH_PORT="${SEC_TEST_SSH_PORT:-22231}"
BLOCKED_PORT="${SEC_TEST_BLOCKED_PORT:-22232}"

qemu-img create -f qcow2 -F qcow2 -b "$(realpath "$IMAGE")" "$OVERLAY" >/dev/null

HOST_ARCH="$(uname -m)"
# Start and quit QEMU with KVM: fails if another hypervisor is holding the CPU extensions
kvm_works() {
    printf '%s\n' '{"execute":"qmp_capabilities"}' '{"execute":"quit"}' \
        | timeout 5 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio >/dev/null 2>&1
}
SECBOOT_PREF="${SECBOOT:-auto}"
SECBOOT_ACTIVE=0
MAX_ITERS=75
QEMU_BIN="qemu-system-x86_64"
QEMU_ARGS=()

if [ "$ARCH" = "arm64" ]; then
    QEMU_BIN="qemu-system-aarch64"
    AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.fd"
    AAVMF_VARS_SRC="/usr/share/AAVMF/AAVMF_VARS.fd"
    if [ "$SECBOOT_PREF" != "0" ] && [ -f /usr/share/AAVMF/AAVMF_CODE.ms.fd ] && [ -f /usr/share/AAVMF/AAVMF_VARS.ms.fd ]; then
        AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.ms.fd"
        AAVMF_VARS_SRC="/usr/share/AAVMF/AAVMF_VARS.ms.fd"
        SECBOOT_ACTIVE=1
        echo "--> UEFI Secure Boot enabled (AAVMF_CODE.ms.fd)"
    fi
    cp "$AAVMF_VARS_SRC" "${TMP_DIR}/vars.fd"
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
        -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22,hostfwd=tcp:127.0.0.1:${BLOCKED_PORT}-:18888"
        -device "virtio-net-pci,netdev=net0,romfile="
        -drive "if=pflash,format=raw,readonly=on,file=${AAVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/vars.fd"
    )
    if [ "$HOST_ARCH" = "aarch64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
        QEMU_ARGS+=(-enable-kvm -cpu host)
    else
        echo "--> Notice: Running arm64 under TCG software emulation"
        QEMU_ARGS+=(-accel tcg -cpu cortex-a72)
        MAX_ITERS=160
    fi
else
    MACHINE_ARG="q35"
    OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
    OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.fd"
    if [ "$SECBOOT_PREF" != "0" ] && [ -f /usr/share/OVMF/OVMF_CODE_4M.ms.fd ] && [ -f /usr/share/OVMF/OVMF_VARS_4M.ms.fd ]; then
        MACHINE_ARG="q35,smm=on"
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.ms.fd"
        OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.ms.fd"
        SECBOOT_ACTIVE=1
        echo "--> UEFI Secure Boot enabled (OVMF_CODE_4M.ms.fd)"
    elif [ ! -f "$OVMF_CODE" ]; then
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
        OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS.fd"
    fi
    cp "$OVMF_VARS_SRC" "${TMP_DIR}/vars.fd"
    QEMU_ARGS=(
        -machine "$MACHINE_ARG"
        -m 1536
        -smp 2
        -nographic
        -serial "file:${SERIAL_LOG}"
        -monitor none
        -drive "file=${OVERLAY},if=virtio,format=qcow2"
        -drive "file=${TMP_DIR}/seed.iso,media=cdrom,readonly=on"
        -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22,hostfwd=tcp:127.0.0.1:${BLOCKED_PORT}-:18888"
        -device "virtio-net-pci,netdev=net0,romfile="
    )
    if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
        QEMU_ARGS+=(-global "driver=cfi.pflash01,property=secure,value=on")
    fi
    QEMU_ARGS+=(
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

echo "============================================================"
echo "==> Security Testing ${IMAGE} (flavor=${FLAVOR}, arch=${ARCH}, secboot=${SECBOOT_ACTIVE})"
echo "============================================================"

"$QEMU_BIN" "${QEMU_ARGS[@]}" &
QEMU_PID=$!

READY=0
for _ in $(seq 1 "$MAX_ITERS"); do
    if ! kill -0 "$QEMU_PID" 2>/dev/null; then
        echo "ERROR: QEMU exited prematurely. Serial log tail:" >&2
        tail -n 50 "$SERIAL_LOG" >&2 || true
        exit 1
    fi
    if ssh "${SSH_OPTS[@]}" "echo ok" >/dev/null 2>&1; then
        READY=1
        break
    fi
    sleep 4
done

if [ "$READY" -ne 1 ]; then
    echo "ERROR: Timed out waiting for SSH. Serial log tail:" >&2
    tail -n 60 "$SERIAL_LOG" >&2 || true
    exit 1
fi

# Wait for cloud-init and fwbull to reach steady state before probing
ssh "${SSH_OPTS[@]}" "set -e
    sudo cloud-init status --wait || true
    for i in \$(seq 1 20); do systemctl is-active --quiet fwbull.service && break; sleep 2; done
    systemctl is-active --quiet fwbull.service
"

echo "==> [1/4] External SSH negative auth tests (password auth rejected for user & root)"
for target_user in monknux root; do
    SSH_NEG_OUT="$(ssh -v \
        -o StrictHostKeyChecking=no \
        -o UserKnownHostsFile=/dev/null \
        -o ConnectTimeout=10 \
        -o BatchMode=yes \
        -o PubkeyAuthentication=no \
        -o PreferredAuthentications=password,keyboard-interactive \
        -p "$SSH_PORT" \
        "${target_user}@127.0.0.1" true 2>&1 || true)"
    if ! grep -Fq "Authentications that can continue: publickey" <<< "$SSH_NEG_OUT"; then
        echo "ERROR: SSH for ${target_user} did not restrict authentication to publickey-only!" >&2
        echo "$SSH_NEG_OUT" >&2
        exit 1
    fi
    if grep -Eq "Authentications that can continue:.*(password|keyboard-interactive)" <<< "$SSH_NEG_OUT"; then
        echo "ERROR: SSH for ${target_user} advertised password or keyboard-interactive auth!" >&2
        echo "$SSH_NEG_OUT" >&2
        exit 1
    fi
    echo "  [ok] External SSH rejects password/kbd-interactive auth for '${target_user}' (publickey-only)"
done

echo "==> [2/4] Active external firewall blocking test (fwbull drops blocked port 18888, allows SSH 22)"
# Positive control: confirm host receives real SSH banner through QEMU forwarding
SSH_BANNER="$(python3 - "$SSH_PORT" <<'PYEOF'
import socket, sys
port = int(sys.argv[1])
with socket.create_connection(("127.0.0.1", port), timeout=5) as s:
    s.settimeout(5)
    data = s.recv(128).decode("utf-8", errors="replace").strip()
    print(data)
PYEOF
)"
if [[ "$SSH_BANNER" != SSH-2.0-* ]]; then
    echo "ERROR: Positive control failed — expected SSH-2.0 banner on port ${SSH_PORT}, got '${SSH_BANNER}'" >&2
    exit 1
fi
echo "  [ok] Positive control: host reached allowed SSH port 22 (${SSH_BANNER})"

# Start a temporary TCP listener on 0.0.0.0:18888 inside the VM, confirm it responds on loopback,
# then probe it externally from the host through QEMU's NIC -> fwbull chain input.
ssh "${SSH_OPTS[@]}" python3 - <<'PYEOF'
import socket, subprocess, sys, time

code = r'''
import socket
s = socket.socket()
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("0.0.0.0", 18888))
s.listen(5)
s.settimeout(90)
while True:
    try:
        conn, _ = s.accept()
        conn.sendall(b"MONKNUX_SEC_PROBE_OPEN\n")
        conn.close()
    except TimeoutError:
        break
'''
with open("/tmp/monknux-sec-probe.err", "wb") as err_file:
    proc = subprocess.Popen(
        ["python3", "-c", code],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=err_file,
        start_new_session=True,
    )
with open("/tmp/monknux-sec-probe.pid", "w") as f:
    f.write(str(proc.pid))

last_err = None
for _ in range(60):
    if proc.poll() is not None:
        break
    try:
        with socket.create_connection(("127.0.0.1", 18888), timeout=5) as c:
            c.settimeout(5)
            data = c.recv(64).decode("utf-8", errors="replace").strip()
            if data == "MONKNUX_SEC_PROBE_OPEN":
                sys.exit(0)
            last_err = f"unexpected payload: {data!r}"
    except OSError as exc:
        last_err = f"{type(exc).__name__}: {exc}"
        time.sleep(0.5)

try:
    child_err = open("/tmp/monknux-sec-probe.err", "r", errors="replace").read().strip()
except OSError:
    child_err = ""
print(
    f"ERROR: temporary guest listener 127.0.0.1:18888 failed to become ready "
    f"(pid={proc.pid}, rc={proc.poll()}, last_err={last_err}, stderr={child_err!r})",
    file=sys.stderr,
)
sys.exit(1)
PYEOF
echo "  [ok] Temporary TCP test listener alive on guest loopback 127.0.0.1:18888"

# Probe blocked port from HOST — fwbull must drop SYN so host never receives the banner
PROBE_RESULT="$(python3 - "$BLOCKED_PORT" <<'PYEOF'
import socket, sys
port = int(sys.argv[1])
try:
    with socket.create_connection(("127.0.0.1", port), timeout=3) as s:
        s.settimeout(3)
        data = s.recv(128).decode("utf-8", errors="replace").strip()
        print("RECEIVED:" + data if data else "BLOCKED_EOF")
except (TimeoutError, socket.timeout, OSError) as exc:
    print("BLOCKED:" + type(exc).__name__)
PYEOF
)"
# Always terminate the temporary listener before evaluating result
ssh "${SSH_OPTS[@]}" 'if [ -f /tmp/monknux-sec-probe.pid ]; then kill "$(cat /tmp/monknux-sec-probe.pid)" 2>/dev/null || true; rm -f /tmp/monknux-sec-probe.pid /tmp/monknux-sec-probe.err; fi'

if grep -Fq "MONKNUX_SEC_PROBE_OPEN" <<< "$PROBE_RESULT"; then
    echo "ERROR: fwbull FAILED to block external TCP connection to closed port 18888 (${PROBE_RESULT})!" >&2
    exit 1
fi
echo "  [ok] Active external probe to port 18888 blocked by fwbull (${PROBE_RESULT})"

echo "==> [3/4] Running in-guest image hygiene, attack-surface, SUID, sysctl & doctor audit"
EXTRA_FLAVOR_CHECKS=""
if [ "$FLAVOR" = "docker" ]; then
    EXTRA_FLAVOR_CHECKS="
    echo '--> Verifying Docker daemon hardening & fwbull container anti-bypass...'
    for i in \$(seq 1 20); do systemctl is-active --quiet docker && break; sleep 2; done
    systemctl is-active --quiet docker
    sudo grep -Eq '^filter_forward[[:space:]]*=[[:space:]]*true' /etc/fwbull/fwbull.toml
    sudo nft list table inet fwbull | grep -q 'chain forward'
    sudo test -f /etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades
    python3 -c '
import json
cfg = json.load(open(\"/etc/docker/daemon.json\"))
assert cfg.get(\"live-restore\") is True, cfg
assert cfg.get(\"log-driver\") == \"json-file\", cfg
opts = cfg.get(\"log-opts\", {})
assert \"max-size\" in opts and \"max-file\" in opts, opts
'
    "
fi

SECBOOT_GUEST_CHECK=""
if [ "$SECBOOT_ACTIVE" -eq 1 ]; then
    SECBOOT_GUEST_CHECK="
    echo '--> Verifying UEFI Secure Boot efivar == 1...'
    sudo test -d /sys/firmware/efi
    sudo od -An -t u1 /sys/firmware/efi/efivars/SecureBoot-* | awk '{print \$NF}' | grep -qx 1
    "
fi

# shellcheck disable=SC2029
GUEST_AUDIT_OUT=$(ssh "${SSH_OPTS[@]}" "set -euo pipefail
    ${SECBOOT_GUEST_CHECK}

    echo '--> Verifying sshd -T effective hardening policy...'
    SSHD_T=\"\$(sudo sshd -T)\"
    check_sshd() {
        local pattern=\"\$1\" label=\"\$2\"
        if ! grep -Eq \"\$pattern\" <<< \"\$SSHD_T\"; then
            echo \"ERROR: sshd -T failed check '\${label}' (expected regex: \${pattern})\" >&2
            grep -iE '^(permitrootlogin|passwordauthentication|permitemptypasswords|kbdinteractiveauthentication|x11forwarding|pubkeyauthentication) ' <<< \"\$SSHD_T\" >&2 || true
            exit 1
        fi
    }
    check_sshd '^permitrootlogin (prohibit-password|without-password|no)\$' 'PermitRootLogin'
    check_sshd '^passwordauthentication no\$' 'PasswordAuthentication'
    check_sshd '^permitemptypasswords no\$' 'PermitEmptyPasswords'
    check_sshd '^kbdinteractiveauthentication no\$' 'KbdInteractiveAuthentication'
    check_sshd '^x11forwarding no\$' 'X11Forwarding'
    check_sshd '^pubkeyauthentication yes\$' 'PubkeyAuthentication'

    echo '--> Verifying /etc/shadow has zero empty or unlocked passwords...'
    BAD_SHADOW=\"\$(sudo awk -F: 'NF >= 2 && (\$2 == \"\" || (\$2 !~ /^[!*]/)) { print \$1 }' /etc/shadow)\"
    if [ -n \"\$BAD_SHADOW\" ]; then
        echo \"ERROR: Unexpected unlocked/empty password accounts in /etc/shadow: \${BAD_SHADOW}\" >&2
        exit 1
    fi
    sudo test ! -s /root/.ssh/authorized_keys || sudo grep -q 'Please login as the user' /root/.ssh/authorized_keys
    test -s /etc/machine-id

    echo '--> Verifying sensitive file permissions & keyring safety...'
    FWBULL_STAT=\"\$(sudo stat -c '%a %U:%G' /etc/fwbull/fwbull.toml)\"
    if [ \"\$FWBULL_STAT\" != '600 root:root' ]; then
        echo \"ERROR: Unexpected /etc/fwbull/fwbull.toml permissions: \${FWBULL_STAT}\" >&2
        exit 1
    fi
    SHADOW_PERM=\"\$(sudo stat -c '%a' /etc/shadow)\"
    case \"\$SHADOW_PERM\" in
        600|640) ;;
        *) echo \"ERROR: Unexpected /etc/shadow mode: \${SHADOW_PERM}\" >&2; exit 1 ;;
    esac
    for hk in /etc/ssh/ssh_host_*_key; do
        [ -f \"\$hk\" ] || continue
        HK_PERM=\"\$(sudo stat -c '%a' \"\$hk\")\"
        if [ \"\$HK_PERM\" != '600' ]; then
            echo \"ERROR: Unexpected SSH host key mode on \${hk}: \${HK_PERM}\" >&2
            exit 1
        fi
    done
    test -f /usr/share/keyrings/monknux-archive-keyring.asc
    ! grep -qi 'PRIVATE KEY' /usr/share/keyrings/monknux-archive-keyring.asc

    echo '--> Verifying non-loopback listening socket allowlist (ss -tuln)...'
    UNEXPECTED_PORTS=\"\$(sudo ss -H -tuln | awk '
        {
            addr = \$5
            if (addr ~ /^127\\./ || addr ~ /^\\[::1\\]:/ || addr ~ /^::1:/ || addr ~ /%lo:/) next
            n = split(addr, parts, \":\")
            port = parts[n]
            if (port != \"22\" && port != \"68\" && port != \"546\") print \$1, addr
        }
    ')\"
    if [ -n \"\$UNEXPECTED_PORTS\" ]; then
        echo \"ERROR: Unexpected non-loopback listening sockets detected:\" >&2
        echo \"\$UNEXPECTED_PORTS\" >&2
        exit 1
    fi

    echo '--> Verifying zero world-writable files in critical system paths...'
    WW_FILES=\"\$(sudo find /etc /usr/bin /usr/sbin /usr/lib/systemd/system -xdev -type f -perm -0002 2>/dev/null || true)\"
    if [ -n \"\$WW_FILES\" ]; then
        echo \"ERROR: World-writable system files found:\" >&2
        echo \"\$WW_FILES\" >&2
        exit 1
    fi

    echo '--> Auditing SUID binaries against minimal Debian server allowlist...'
    SUID_BINS=\"\$(sudo find / -xdev -type f -perm -4000 2>/dev/null | sort)\"
    while IFS= read -r bin; do
        [ -z \"\$bin\" ] && continue
        base=\"\$(basename \"\$bin\")\"
        case \"\$base\" in
            sudo|su|mount|umount|passwd|chfn|chsh|gpasswd|newgrp|fusermount3|newuidmap|newgidmap|unix_chkpwd|ssh-keysign|dbus-daemon-launch-helper|polkit-agent-helper-1|pam_extrausers_chkpwd)
                ;;
            *)
                echo \"ERROR: Unexpected SUID binary found: \${bin}\" >&2
                exit 1
                ;;
        esac
    done <<< \"\$SUID_BINS\"

    echo '--> Verifying all 14 hardened sysctl controls & AppArmor...'
    check_sysctl_eq() {
        local key=\"\$1\" expected=\"\$2\" actual
        actual=\"\$(sudo sysctl -n \"\$key\")\"
        if [ \"\$actual\" != \"\$expected\" ]; then
            echo \"ERROR: sysctl \${key}=\${actual} (expected \${expected})\" >&2
            exit 1
        fi
    }
    check_sysctl_ge() {
        local key=\"\$1\" min_val=\"\$2\" actual
        actual=\"\$(sudo sysctl -n \"\$key\")\"
        if ! [[ \"\$actual\" =~ ^[0-9]+\$ ]] || [ \"\$actual\" -lt \"\$min_val\" ]; then
            echo \"ERROR: sysctl \${key}=\${actual} (expected >= \${min_val})\" >&2
            exit 1
        fi
    }
    check_sysctl_ge net.ipv4.tcp_syncookies 1
    check_sysctl_ge net.ipv4.tcp_rfc1337 1
    check_sysctl_eq net.ipv4.conf.all.rp_filter 2
    check_sysctl_eq net.ipv4.conf.default.rp_filter 2
    check_sysctl_eq net.ipv4.conf.all.accept_redirects 0
    check_sysctl_eq net.ipv4.conf.default.accept_redirects 0
    check_sysctl_eq net.ipv6.conf.all.accept_redirects 0
    check_sysctl_eq net.ipv6.conf.default.accept_redirects 0
    check_sysctl_eq net.ipv4.conf.all.send_redirects 0
    check_sysctl_eq net.ipv4.conf.default.send_redirects 0
    # The kernel sends redirects if either 'all' or the interface allows it: check every interface
    for iface_path in /proc/sys/net/ipv4/conf/*/send_redirects; do
        if [ \"\$(cat \"\$iface_path\")\" != '0' ]; then
            echo \"ERROR: \${iface_path} is not 0\" >&2
            exit 1
        fi
    done
    check_sysctl_eq net.ipv4.conf.all.accept_source_route 0
    check_sysctl_eq net.ipv6.conf.all.accept_source_route 0
    check_sysctl_ge kernel.kptr_restrict 1
    check_sysctl_ge kernel.dmesg_restrict 1
    check_sysctl_ge kernel.unprivileged_bpf_disabled 1
    check_sysctl_ge kernel.yama.ptrace_scope 1
    check_sysctl_ge fs.protected_hardlinks 1
    check_sysctl_ge fs.protected_symlinks 1
    AA_ENABLED=\"\$(cat /sys/module/apparmor/parameters/enabled 2>/dev/null || echo missing)\"
    if [ \"\$AA_ENABLED\" != 'Y' ]; then
        echo \"ERROR: AppArmor not enabled (/sys/module/apparmor/parameters/enabled=\${AA_ENABLED})\" >&2
        exit 1
    fi

    ${EXTRA_FLAVOR_CHECKS}

    echo '--> Verifying monknuxctl doctor --json reports zero failures & schema_version == 1...'
    DOCTOR_JSON=\"\$(sudo monknuxctl doctor --json)\"
    python3 - \"\$DOCTOR_JSON\" <<'PYEOF'
import json, sys
report = json.loads(sys.argv[1])
assert report.get(\"schema_version\") == 1, report
summary = report.get(\"summary\", {})
if summary.get(\"fail\", 1) != 0:
    print(json.dumps(report, indent=2), file=sys.stderr)
    sys.exit(1)
print(f\"  [ok] monknuxctl doctor: ok={summary['ok']} warn={summary['warn']} fail={summary['fail']}\")
PYEOF

    echo 'IMAGE_SECURITY_AUDIT_OK'
    sudo poweroff
" 2>&1 || true)

echo "$GUEST_AUDIT_OUT"
if ! grep -Fq "IMAGE_SECURITY_AUDIT_OK" <<< "$GUEST_AUDIT_OUT"; then
    echo "ERROR: In-guest security audit failed!" >&2
    exit 1
fi

echo "==> [4/4] Waiting for clean QEMU shutdown"
for _ in $(seq 1 20); do
    kill -0 "$QEMU_PID" 2>/dev/null || break
    sleep 1
done
if kill -0 "$QEMU_PID" 2>/dev/null; then
    kill "$QEMU_PID" 2>/dev/null || true
fi
wait "$QEMU_PID" 2>/dev/null || true
QEMU_PID=""

echo ""
echo "PASS: ALL IMAGE SECURITY CHECKS PASSED (${IMAGE}, flavor=${FLAVOR}, arch=${ARCH}, secboot=${SECBOOT_ACTIVE})"
