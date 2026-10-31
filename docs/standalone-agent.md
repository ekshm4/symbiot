# Run symbiotd independently

The Agent-only package does not need the desktop, GTK or WebKit. Install an
Agent on each Linux computer you want to monitor; run the desktop on your control
computer. Every Agent keeps its own encrypted data and persistent identity.

## Build and install

Clone only the Agent branch when building on a computer that does not need the desktop source:

~~~sh
git clone --single-branch --branch gpt/standalone-agent https://github.com/ekshm4/symbiot.git symbiot-gpt-agent
cd symbiot-gpt-agent
~~~

This branch is a copy of the Agent from `gpt/frontend-replacement`; it does not move or remove the Agent from that branch. Its package includes the Agent and CLI, not the desktop App.

Build the probes and Agent in this GPT checkout:

~~~sh
cd agent/symbiotd-ebpf
cargo +nightly build --release
cd ../symbiotd
cargo build --release --features ebpf
cd ../..
python3 packaging/gpt/build.py
~~~

Use --offline on the Cargo commands only when dependencies are already cached.

The packaging machine needs Rust build tools, the nightly eBPF toolchain, Debian
package tools including `dpkg-shlibdeps` (`dpkg-dev`), and the eBPF build
dependencies listed by the workspace. The builder derives runtime shared-library
dependencies from the produced binaries and fails if Debian package metadata is
missing; it does not assume that libc is the only runtime dependency.

For an explicit development package use the debug Agent build and
python3 packaging/gpt/build.py --debug. Packages appear under target/gpt-packages.
The package records the actual ELF libc requirement. Only this PC is verified;
use the same architecture and a compatible libc, or build on the target system.

### Install from a private release

The `agent-v0.1.0-gpt1` prerelease supplies separate amd64 packages for Ubuntu
20.04, 22.04, 24.04 and 26.04 plus `install-agent.sh`. Use a fine-grained GitHub
token with read-only **Contents** permission for `ekshm4/symbiot`. On the target
PC or container, download the package for its own Ubuntu version:

~~~bash
if (( EUID == 0 )); then
  apt-get update && apt-get install -y --no-install-recommends curl ca-certificates jq
else
  sudo apt-get update && sudo apt-get install -y --no-install-recommends curl ca-certificates jq
fi
. /etc/os-release
test "$ID" = ubuntu && test "$(dpkg --print-architecture)" = amd64
read -rs -p 'GitHub read-only token: ' GH_TOKEN; echo
release=$(curl -fsSL -H "Authorization: Bearer $GH_TOKEN" -H 'Accept: application/vnd.github+json' \
  https://api.github.com/repos/ekshm4/symbiot/releases/tags/agent-v0.1.0-gpt1)
deb="symbiot-gpt-agent_0.1.0+gpt1_ubuntu${VERSION_ID}_amd64.deb"
for name in install-agent.sh "$deb"; do
  id=$(printf '%s' "$release" | jq -er --arg name "$name" '.assets[] | select(.name == $name) | .id')
  curl -fL -H "Authorization: Bearer $GH_TOKEN" -H 'Accept: application/octet-stream' \
    -o "$name" "https://api.github.com/repos/ekshm4/symbiot/releases/assets/$id"
done
unset GH_TOKEN release
bash -n install-agent.sh && dpkg-deb --field "$deb" Package Version Architecture
read -r -p 'Paste the main PC SSH public key: ' MAIN_PC_PUBLIC_KEY
if (( EUID == 0 )); then
  bash install-agent.sh --key "$MAIN_PC_PUBLIC_KEY"
else
  sudo bash install-agent.sh --key "$MAIN_PC_PUBLIC_KEY"
fi
unset MAIN_PC_PUBLIC_KEY
~~~

Use the main PC's public SSH key; never copy its private key to the Agent.
The installer creates a trusted SSH account named `symbiot`, grants it
owner-level `symbiot-gpt` access, starts the Agent and SSH, prints the server
host-key fingerprint, and shows the exact strict SSH check for the main PC.
Pass `--user NAME` to choose another SSH account or `--deb FILE` to install a
local package explicitly. Rerunning the command after a container restart
starts anything that stopped without duplicating the account or key.

For a container, publish SSH only where the main PC can reach it, for example
`-p 127.0.0.1:2222:22`, and persist `/var/lib/symbiot-gpt` for Agent identity
and evidence. If containers will be **recreated**, persist `/etc/ssh` as well
so their SSH host key stays trusted. The container needs its startup command
to rerun the installer; `docker restart` alone does not start background
processes installed during a previous run. An unprivileged container sees
its own container activity and may use `/proc` capture.

Verify the printed host-key fingerprint through a trusted channel before
accepting it on the main PC. Then run the printed `ssh -F /dev/null` check,
replacing `HOST` and `PORT`, and add the computer in **Settings → General →
Monitoring → Computers & connection**. No Agent TCP port or firewall rule is
created by the installer.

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

## Connect another PC to the main desktop

Each monitored Linux PC runs its own Agent and keeps its own encrypted data. The main desktop opens an encrypted OpenSSH session directly to the selected PC. SSH carries Agent RPC over standard input and output to the installed relay. There is no central manager, reverse tunnel, Agent TCP listener, or Agent port to expose.

### On each PC you want to monitor

1. Copy the Agent package built above to that PC. From the main PC, for example:

   ~~~sh
   scp target/gpt-packages/symbiot-gpt-agent_VERSION_ARCH.deb USER@REMOTE_IP:~/
   ~~~

   Replace VERSION_ARCH, USER and REMOTE_IP. The package architecture and libc requirement must match the remote PC.
2. On the remote PC, install the package and grant your trusted SSH account Agent access:

   ~~~sh
   sudo apt install ./symbiot-gpt-agent_VERSION_ARCH.deb
   sudo usermod -aG symbiot-gpt USER
   sudo systemctl enable --now symbiot-gpt-agent
   ~~~

   Log out and sign in again so the group change takes effect. Membership in symbiot-gpt grants owner-level access, including action confirmations.
3. If the remote PC does not already accept SSH, install and enable OpenSSH server. On Debian/Ubuntu:

   ~~~sh
   sudo apt install openssh-server
   sudo systemctl enable --now ssh
   ~~~

   Allow the SSH port through that PC's firewall as appropriate for your network. Do not expose the Agent socket.
4. Check the Agent locally on the remote PC:

   ~~~sh
   sudo systemctl status symbiot-gpt-agent
   symbiot-gpt status
   symbiot-gpt doctor
   id -nG
   test -S /run/symbiot-gpt/symbiotd.sock && echo socket-ok
   ~~~

   The group list must include symbiot-gpt and the socket check should print socket-ok. Doctor and module health show degraded capture or kernel-probe failures.

### On the main PC

1. Set up SSH key login to USER@REMOTE_IP. Verify the remote host-key fingerprint through a trusted channel before accepting it. The desktop uses strict host-key checking and will not accept an unknown or changed key for you. Test noninteractive access:

   ~~~sh
   ssh -F /dev/null -o BatchMode=yes -o StrictHostKeyChecking=yes -p 22 USER@REMOTE_IP 'id -nG; test -S /run/symbiot-gpt/symbiotd.sock && echo socket-ok'
   ~~~

   Replace 22 if needed. You should see symbiot-gpt among the groups and socket-ok. The app ignores custom SSH configuration and aliases (-F /dev/null); use a default OpenSSH key or load your chosen key into ssh-agent. Resolve password or host-key prompts in OpenSSH first.
2. In **Settings → General → Monitoring → Computers & connection → Add a computer**, add the remote PC's name, actual hostname or IP, SSH account and port. Save, then choose **Connect**. Saving alone does not connect. Use the machine menu to switch between that PC and This PC.
   Each saved computer also has a **Start listening** switch. Listening can be enabled for several computers independently. Stopping listening ends this desktop's event subscription and alert refresh for that computer; it does not stop the remote Agent or erase its retained history. A connected idle SSH session can remain open. Re-enabling retrieves the latest retained window and labels a gap if older events cannot be recovered. Desktop notices remain opt-in and name the computer that raised a new urgent alert.
3. Check the selected machine's name and SSH identity before reviewing data or confirming an action. Each Agent owns its events, plans and audit records. The desktop keeps the assistant conversation locally for each machine.

Monitoring runs `/usr/lib/symbiot-gpt/symbiotd --relay` over SSH. That relay opens `/run/symbiot-gpt/symbiotd.sock`; it does not start another Agent. The SSH account's Unix-socket permissions still apply. The main PC's private temporary socket is removed when the connection closes.

### Remote Terminal and coding

With a remote machine selected, **Terminal → Command** opens an interactive SSH shell as the saved SSH account. Its live screen is transient. The Agent audits the shell session's start and finish without saving its output or individual commands. Close the shell before switching machines. Human shell input is separate from the coding agent and is not subject to its workspace sandbox.

For **Plan** or **Build**, enter the full path to a project folder on that remote machine and choose **Open remote folder**. The installed `symbiot-coding-helper` runs as the SSH account over a separate fixed SSH stdio command; it opens no listener and never runs as root. It uses the same workspace path rules, reviewable change sets and checkpoints as local coding. Commands and tests run only when a sandbox is available; a container that forbids unprivileged namespaces can still read, plan and propose edits. Every remote coding call is tied to the current SSH connection. Monitoring read tools can add context, while security actions remain proposals requiring the normal confirmation flow.

Changing machines clears displayed observations and screen context, then restores that machine's locally saved assistant conversation. Conversations persist across pages and app restarts and can be cleared in Settings; they are not exported. Native RPC requests and event pushes are scoped to a connection generation. Plans retain their originating Agent identity, confirmation names the target machine, and SSH confirmations are audited as human:ssh-app.

### If it does not connect

- **Unknown or changed host key:** verify the fingerprint out of band, then correct OpenSSH's trust record yourself. The app will not override it.
- **Permission denied:** check key login with the command above, then check id -nG after a fresh login. Group changes do not affect an existing SSH session.
- **Relay or socket error:** verify the package is installed, the remote symbiot-gpt-agent service is running, and the socket exists. Run symbiot-gpt doctor on that PC.
- **Timeout:** check the remote address, SSH port, SSH service, firewall and VPN reachability. Only SSH needs to be reachable.
- **Connected but no observations:** check capture health and activity on the selected PC. The relay cannot create events that the Agent has not captured.

Custom SSH aliases, jump hosts, password prompts, reverse tunnels and direct TLS pairing are not implemented in this connection form. Keys and host trust remain with OpenSSH; passwords/private keys are never stored in the app. To revoke access, revoke the SSH key or Agent group membership on that computer. Forget only removes a saved desktop entry. Finish or close a running terminal command or SSH shell before switching machines.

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
the P04 contract in `project-docs/99-integration/reliability-additions/tech.md`.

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
