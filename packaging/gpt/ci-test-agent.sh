#!/usr/bin/env bash
# Run inside a fresh matching Ubuntu image with the package mounted at /release.
set -euo pipefail
version=${1:?Ubuntu version required}
# shellcheck disable=SC1091
. /etc/os-release
[[ ${ID:-} == ubuntu && ${VERSION_ID:-} == "$version" ]] || { echo 'Wrong test image' >&2; exit 1; }
deb="/release/symbiot-gpt-agent_0.1.0+gpt1_ubuntu${version}_amd64.deb"
[[ -f $deb ]] || { echo "Missing package: $deb" >&2; exit 1; }
cd /release
sha256sum -c "${deb}.sha256"
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends ca-certificates openssh-client
ssh-keygen -q -t ed25519 -N '' -f /tmp/release-test-key
bash /release/install-agent.sh --key "$(cat /tmp/release-test-key.pub)" --deb "$deb"
test -S /run/symbiot-gpt/symbiotd.sock
symbiot-gpt status

# The same command must not duplicate the key or start a second daemon.
bash /release/install-agent.sh --key "$(cat /tmp/release-test-key.pub)" --deb "$deb"
test "$(wc -l < /home/symbiot/.ssh/authorized_keys)" -eq 1

for attempt in 1 2 3 4 5; do
    ssh-keyscan -T 2 -p 22 127.0.0.1 2>/dev/null > /tmp/release-known-hosts && [[ -s /tmp/release-known-hosts ]] && break
    sleep 1
done
test -s /tmp/release-known-hosts
ssh -F /dev/null -i /tmp/release-test-key -o IdentitiesOnly=yes -o BatchMode=yes \
    -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/tmp/release-known-hosts \
    symbiot@127.0.0.1 'id -nG; test -S /run/symbiot-gpt/symbiotd.sock && echo socket-ok; symbiot-gpt status' \
    | tee /tmp/release-ssh-check
grep -q symbiot-gpt /tmp/release-ssh-check
grep -q socket-ok /tmp/release-ssh-check

# Exercise the installed stdio relay, including its Agent handshake.
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"client":"release-test","actor":"human:ssh-app","client_version":"0.1.0","protocol":"1.0","features":[]}}' \
    | timeout 15 ssh -F /dev/null -i /tmp/release-test-key -o IdentitiesOnly=yes \
        -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/tmp/release-known-hosts \
        symbiot@127.0.0.1 '/usr/lib/symbiot-gpt/symbiotd --relay' \
    | tee /tmp/release-relay-check
grep -q '"id":1' /tmp/release-relay-check
grep -q '"result"' /tmp/release-relay-check
