# Adding Checks to `monknuxctl doctor`

> Available from Monknux OS `0.5.0`. For authors of packages.

A package can add its own checks to `monknuxctl doctor` by installing a program in `/usr/libexec/monknux/doctor.d/`. Nothing in Monknux OS needs to change, and the checks disappear when the package is removed.

## Example

`/usr/libexec/monknux/doctor.d/backup`, with mode `0755`:

```sh
#!/bin/sh
exec /usr/libexec/monknux/monknux-backup doctor-checks
```

It prints:

```json
{
  "schema_version": 1,
  "checks": [
    { "id": "last_run", "status": "ok", "message": "Last complete backup: 3 hours ago" },
    {
      "id": "restore_test",
      "status": "warn",
      "message": "No restore test in the last 45 days",
      "hint": "Run `sudo monknuxctl backup verify`."
    }
  ]
}
```

The report shows them in the `backup` category, as `backup.last_run` and `backup.restore_test`.

## Rules for the Program

- **Name:** lowercase letters, digits, and `-`, starting with a letter. It becomes the category and the prefix of the IDs. Files with other names are ignored, and so are the names of the built-in checks: `firewall`, `fw`, `ssh`, `updates`, `kernel`, `system`, and `containers`.
- **Output:** only the JSON described in [`monknuxctl-doctor-checks.schema.json`](../schemas/v1/monknuxctl-doctor-checks.schema.json), up to 64 KiB. Error output is discarded.
- **Exit status:** `0` whenever it could check, even if a check failed.
- **Time:** it is stopped after 5 seconds. Aim for much less, do not use the network, and leave no process running.
- **No changes:** it only reads. It runs without arguments, with a minimal environment, and as the user who runs `doctor`, which may not be root.
- **No secrets:** the report is often shared.

## Choosing the Status

| Status | Use it when |
|---|---|
| `ok` | It works as expected |
| `warn` | It needs attention, or could not be checked without root |
| `fail` | Something that the administrator turned on is not working. `doctor` then exits with status `1` |

If the package is installed but not set up, print an empty list of checks: installing a package must not make `doctor` report a problem. Keep the IDs stable, because monitoring tools use them.

## When the Program Breaks These Rules

If it cannot run, takes too long, exits with an error, or prints anything else, all its checks are replaced by one warning, `<name>.doctor`, with the reason. The other checks are not affected.

## Compatibility

`schema_version` `1` follows the [guarantee of the `v1` schemas](../schemas/v1/README.md#compatibility-guarantee). Fields that this version does not know are ignored. The output of `monknuxctl doctor --json` keeps its `v1` schema, where `id` and `category` accept any text: tools that read it must accept values they do not know.
