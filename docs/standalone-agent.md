# Run symbiotd independently

The Agent-only package does not need the desktop, GTK or WebKit. Install an
Agent on each Linux computer you want to monitor; run the desktop on your control
computer. Every Agent keeps its own encrypted data and persistent identity.

## Build and install

Build the probes and Agent in this GPT checkout:

~~~sh
cd agent/symbiotd-ebpf
cargo +nightly build --offline --release
cd ../symbiotd
cargo build --offline --release --features ebpf
cd ../..
python3 packaging/gpt/build.py
~~~

The packaging machine needs Rust build tools, the nightly eBPF toolchain, Debian
package tools including `dpkg-shlibdeps` (`dpkg-dev`), and the eBPF build
dependencies listed by the workspace. The builder derives runtime shared-library
dependencies from the produced binaries and fails if Debian package metadata is
missing; it does not assume that libc is the only runtime dependency.

For an explicit development package use the debug Agent build and
python3 packaging/gpt/build.py --debug. Packages appear under target/gpt-packages.
The package records the actual ELF libc requirement. Only this PC is verified;
use the same architecture and a compatible libc, or build on the target system.

Copy the package to the monitored computer, then install it there:

~~~sh
sudo apt install ./symbiot-gpt-agent_VERSION_ARCH.deb
sudo usermod -aG symbiot-gpt YOUR_ACCOUNT
~~~

Log out and back in after adding the account. The symbiot-gpt group grants trusted
owner access to the Agent, including plan confirmations. It is not a viewer role.

~~~sh
symbiot-gpt status
symbiot-gpt doctor
symbiot-gpt events tail
sudo systemctl status symbiot-gpt-agent
~~~

The installed executable can also run directly as
/usr/lib/symbiot-gpt/symbiotd --gpt. The systemd service supplies runtime
directories, capability limits and restart handling; direct startup needs the
same directories and appropriate privileges. Kernel probe failures are reported
in module health and fall back explicitly rather than claiming successful capture.

## Connect the desktop through SSH

1. Establish ordinary SSH key login to the monitored computer and verify its
   host fingerprint through a trusted channel. The app requires an already
   trusted host. Use a standard OpenSSH key or one loaded into your SSH agent.
2. In desktop Settings → General → Monitoring → Monitored machines, add a
   machine name, hostname/IP, SSH account and port.
3. Save, then choose Connect. Saving alone does not initiate a connection.
4. Use the machine menu to switch between that computer and This PC.

The native app executes only the fixed remote command
/usr/lib/symbiot-gpt/symbiotd --relay through system OpenSSH. The relay opens the
existing /run/symbiot-gpt/symbiotd.sock and forwards RPC bytes over encrypted SSH.
It starts no Agent, opens no public Agent port and grants no additional rights.
The remote OS checks the SSH account's access to the Unix socket.

Custom SSH aliases, jump hosts, password prompts, reverse tunnels and direct TLS
pairing are not implemented in this connection form. SSH settings are isolated
from user forwarding/command configuration. Keys and host trust remain with
OpenSSH; passwords/private keys are never stored in the app. Metadata for saved
computers remains local. To revoke access, revoke the SSH key or Agent group
membership on that computer. Forget only removes a saved entry.

Changing machines clears displayed observations and screen context, then restores
that computer’s locally saved assistant conversation. Conversations persist across
pages and app restarts and can be cleared in Settings; they are not exported. Native
RPC requests and event pushes are scoped to a connection generation; plans retain
their originating Agent identity, and confirmation names the target machine.
SSH confirmations are audited as human:ssh-app. Finish or close a running local
terminal command before switching. The interactive terminal belongs to This PC;
select it and run ssh normally when you want an interactive remote shell.

## Trust offline content

The Agent accepts an offline IOC or vulnerability JSON bundle as explicitly
unverified by default. To verify publisher signatures, add an Ed25519 public
key to `/etc/symbiot-gpt/symbiotd.toml`:

~~~toml
[content.trusted_ed25519_keys]
owner = "<64 hexadecimal characters of the publisher public key>"
~~~

Keep the matching private signing key with the publisher, outside the Agent
and desktop. Restart `symbiot-gpt-agent` after editing the configuration. An
invalid key or content setting refuses the new configuration; a valid SIGHUP
reload can also replace the trusted-key set. In Modules, choose a signed JSON
file and select verified import. The Agent validates the signature before
activating it, records the key ID, and leaves the previous generation active
if validation fails. You may explicitly choose unverified import instead; it
never grants trusted provenance. IOC matches remain a read-only Rules preview,
and vulnerability feeds do not yet produce assessment verdicts.

The signature envelope uses `algorithm: "ed25519"`, a configured `key_id`,
and a 128-character hexadecimal `value`. It signs the bytes described in
the P04 contract in `symbiot-docs/99-integration/reliability-additions/tech.md`.

## Isolation and recovery

The GPT package has its own service, CLI wrapper, configuration, state and
runtime paths. It does not replace symbiotd.service or /usr/bin/symbiotd. Automatic
GPT desktop discovery uses GPT sockets; an explicit SYMBIOT_SOCKET override is
still supported.

Before a package upgrade, the maintainer script stops only the GPT service and
backs up its state and encryption key together under /var/backups/symbiot-gpt
with private permissions. The previous package and matching backup are the
rollback inputs. Removing/purging the package preserves data, keys and backups;
deleting them is a separate owner action. Installed upgrade/rollback acceptance
still needs administrator access on this PC.

For a separately portable, passphrase-protected Agent database copy, stop the
service and run `sudo symbiot-gpt backup --output /path/to/agent.symbiot`. Enter
and repeat the passphrase at the hidden prompts; it is not stored in shell
history, process arguments, or the environment. Restore only onto the same Agent
installation with its original `storage.key`: run
`sudo symbiot-gpt restore --input /path/to/agent.symbiot` and type `RESTORE`
when prompted. Restore validates the encrypted file and matching Agent identity
before replacing the database, and retains the previous database beside it as a
recovery copy. A missing storage key or backup from another Agent is refused.
Machine configuration is not included. Add `--gpt` when using the shared
`symbiot` binary directly; use `--db`, `--key`, `--lock`, and `--socket` for custom paths.

## Checks

~~~sh
python3 tools/dev/check-ssh.py
python3 packaging/gpt/test_package.py -v
~~~

The SSH acceptance check creates an independent real Agent and temporary
loopback SSH server with private disposable keys. System SSH configuration and
user keys/known_hosts are not edited. The check exercises the same native relay,
RPC, socket cleanup and changed-host-key refusal. It is not a test of another PC.

References: [OpenSSH client configuration](https://man.openbsd.org/ssh_config),
[OpenSSH server configuration](https://man.openbsd.org/sshd_config).
