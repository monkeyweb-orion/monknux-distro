# Optional Packages

Optional packages add features that not every server needs. They have their own releases, come from the same [signed APT repository](APT-REPOSITORY.md) for `amd64` and `arm64`, and are never part of the images or the ISO.

| Package | What it does | Status | Command |
|---|---|---|---|
| [`monknux-harden`](https://github.com/monkeyweb-orion/monknux-harden) | Checks the server against ANSSI BP-028 and Ubuntu 24.04 STIG rules, and can apply and undo kernel, SSH, and `sudo` settings, auditing, and a daily file check | `0.3` | `monknuxctl harden` |
| [`monknux-backup`](https://github.com/monkeyweb-orion/monknux-backup) | Encrypted daily backups to Cloudflare R2, Amazon S3, or compatible storage, with a monthly restore test | `0.1`, beta | `monknuxctl backup` |
| [`monknux-tunnel`](https://github.com/monkeyweb-orion/monknux-tunnel) | Private access to the server with WireGuard, with a QR code for phones | `0.1` | `monknuxctl tunnel` |
| [`monknux-file-explorer`](https://github.com/monkeyweb-orion/monknux-file-explorer) | File explorer with document preview for the terminal | `0.1`, alpha | `monknux` |

---

## 1. Install and Remove

```bash
sudo apt update
sudo apt install monknux-harden
sudo apt install monknux-backup
sudo apt install monknux-tunnel
sudo apt install monknux-file-explorer
```

Install only the ones you need. Installing a package does not change any setting or turn anything on.

`monknuxctl harden` and `monknuxctl backup` need Monknux OS `0.5.0` or later, and `monknuxctl tunnel` needs `0.5.1`. Check with `monknuxctl status`, and update with `sudo apt update && sudo apt upgrade`. If the package is missing, the command shows how to install it and exits with status `127`.

To remove a package, use `sudo apt remove` with its name. Before that:

- **`monknux-harden`:** run `sudo monknuxctl harden undo` if you want the previous settings back. Removing the package keeps what was applied, but the daily file check stops.
- **`monknux-backup`:** removing it stops the daily backups. The backups already in the bucket, and the password in `/etc/monknux-backup`, are kept.
- **`monknux-tunnel`:** removing it turns the tunnel off, closes its port, and opens SSH if it was limited. Connect without the tunnel before removing it. The keys and the devices are kept, unless you use `sudo apt purge`.

---

## 2. Security Rules (`monknuxctl harden`)

```bash
sudo monknuxctl harden report              # checks the server, changes nothing
sudo monknuxctl harden report --all        # every detail and all 275 rules
sudo monknuxctl harden plan reinforced     # shows the changes, without applying them
sudo monknuxctl harden apply reinforced
sudo monknuxctl harden confirm             # from a new SSH connection, within 120 seconds
sudo monknuxctl harden status
sudo monknuxctl harden undo                # puts back the last change
```

- **Confirm from a new SSH connection.** Without confirmation, the change is undone after 120 seconds, or when the server restarts.
- **Root can no longer log in with SSH** after `apply`. If no other account has both an SSH key and full access to `sudo`, nothing is applied.
- `report` exits with status `3` if a rule failed.

Auditing and file integrity are included if their packages are installed:

```bash
sudo apt install auditd aide
sudo monknuxctl harden apply reinforced    # and then confirm, as above
sudo ausearch -i -k monknux-accounts       # who changed the accounts
sudo monknuxctl harden files               # changed files to review; "files check" checks now
sudo monknuxctl harden files accept        # accepts them, after showing them
```

- `auditd` records changes to accounts, `sudo`, and cron, and uses of privileged programs, in up to 256 MB of logs. For that, `num_logs` is changed in `/etc/audit/auditd.conf`.
- AIDE checks programs and settings every day. Files that are as their Debian package installs them need no review, but your own changes to `/etc` do.

This is not a certification, and does not claim STIG or ANSSI compliance. See the [decision for each rule](https://monknux.monkey.eng.br/hardening-rules.html).

---

## 3. Encrypted Backups (`monknuxctl backup`)

> **Beta:** tested with MinIO and a simulated S3 service, and not yet against real R2 or S3 buckets. Keep another backup of anything important.

Create one bucket and one access key **for each server**. The key must read, write, list, and delete objects in that bucket only. Then run the setup for your provider:

```bash
sudo monknuxctl backup setup --provider r2 --account-id ACCOUNT_ID --bucket BUCKET
sudo monknuxctl backup setup --provider s3 --region REGION --bucket BUCKET
sudo monknuxctl backup setup --provider custom --endpoint https://s3.example.com --bucket BUCKET
```

It asks for the access key, turns on the daily backups, and shows a **recovery kit** once. Save it outside the server: without the password in it, nobody can open the backups.

```bash
monknuxctl backup status                   # last results
sudo monknuxctl backup run                 # back up now
sudo monknuxctl backup list
sudo monknuxctl backup verify              # test that the backups can be restored
sudo monknuxctl backup restore latest --target /var/restore
sudo monknuxctl backup restore latest --source postgresql --target /var/restore-db
```

- **Included:** `/etc`, `/home`, `/root`, `/srv`, `/opt`, `/usr/local`, `/var/www`, the list of packages, and PostgreSQL and MariaDB if they are running during the setup.
- **Not included unless you add them:** container volumes, databases in containers, and other folders. Edit `/etc/monknux-backup/backup.toml`.
- `restore` only writes to an empty folder, never over the running system.
- Someone who controls the server as root can also delete its backups.

---

## 4. Private Access (`monknuxctl tunnel`)

Reach SSH, admin panels, and databases from your devices, without exposing them to the internet.

```bash
sudo monknuxctl tunnel setup                            # creates the tunnel and opens its port in fwbull
sudo monknuxctl tunnel add phone                        # shows a QR code for the WireGuard app
sudo monknuxctl tunnel add laptop --output laptop.conf  # or a file to import
sudo monknuxctl tunnel status
sudo monknuxctl tunnel remove phone
```

- If your provider has a firewall of its own, open UDP port `51820` there too.
- **Devices reach every port of the server**, including the ones that `fwbull` closes to the internet. Remove the devices you lose.
- Only the traffic to the server goes through the tunnel. It is not a VPN to browse the internet.

To accept SSH only through the tunnel:

```bash
sudo monknuxctl tunnel limit-ssh
sudo monknuxctl tunnel confirm    # from a new SSH connection through the tunnel, within 120 seconds
sudo monknuxctl tunnel open-ssh   # accepts SSH from any network again
```

Without confirmation, the limit is undone, also if the server restarts. If the tunnel stops working, SSH opens again so that you are not locked out.

---

## 5. File Explorer (`monknux`)

```bash
monknux              # current folder
monknux /etc         # another folder
monknux notes.md     # open a file directly
monknux --lang pt-BR # en, pt-BR, es, or fr
```

Use the arrows and `Enter` to move and open, `f` to search by name, `F` to search inside files, `?` for all keys, and `q` to quit. The interface follows the language of the system. Install `poppler-utils` for better text from PDF files.

---

## 6. Checks in `monknuxctl doctor`

From Monknux OS `0.5.0`, `sudo monknuxctl doctor` also shows the state of the optional packages in use:

| Check | What it shows |
|---|---|
| `harden.settings` | Whether the applied settings are still in place |
| `harden.confirmation` | Whether a change is waiting for confirmation |
| `harden.files` | Whether there are changed files to review |
| `backup.schedule` | Whether the daily backups are on |
| `backup.last_run` | The last backup |
| `backup.restore_test` | The last restore test |
| `tunnel.service` | Whether the tunnel is on |
| `tunnel.firewall` | Whether the port of the tunnel is open |
| `tunnel.ssh` | Whether SSH is limited to the tunnel |

They appear only after a level is applied or the backup or the tunnel is set up. The `backup.*` checks need a version of `monknux-backup` later than `0.1.0`.

To add checks from your own package, see [DOCTOR-CHECKS.md](DOCTOR-CHECKS.md).
