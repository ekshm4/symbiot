#!/usr/bin/env bash
# Install a private-release Agent package on an Ubuntu host or container.
set -euo pipefail

die() { printf 'install-agent: %s\n' "$*" >&2; exit 1; }
usage() { printf 'Usage: sudo bash install-agent.sh --key "SSH_PUBLIC_KEY" [--user symbiot] [--deb FILE]\n'; }

(( EUID == 0 )) || die 'run as root'
command -v apt-get >/dev/null || die 'apt-get is required'
command -v dpkg-deb >/dev/null || die 'dpkg-deb is required'

key=''
ssh_user='symbiot'
deb=''
while (( $# )); do
    case "$1" in
        --key|--user|--deb)
            (( $# >= 2 )) || die "$1 needs a value"
            case "$1" in
                --key) key=$2 ;;
                --user) ssh_user=$2 ;;
                --deb) deb=$2 ;;
            esac
            shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown option: $1" ;;
    esac
done

[[ -n $key && $key != *$'\n'* && $key != *$'\r'* ]] || die 'provide one SSH public-key line with --key'
[[ $ssh_user =~ ^[a-z_][a-z0-9_-]*$ && $ssh_user != root ]] || die 'invalid SSH account name'

arch=$(dpkg --print-architecture)
[[ $arch == amd64 ]] || die "this prerelease only supports amd64 (found $arch)"
# Ubuntu packages are built on each named LTS release, not inferred from glibc.
# shellcheck disable=SC1091
. /etc/os-release
[[ ${ID:-} == ubuntu && ${VERSION_ID:-} =~ ^(20|22|24|26)\.04$ ]] || die 'this prerelease supports Ubuntu 20.04, 22.04, 24.04, and 26.04 only'

if [[ -z $deb ]]; then
    shopt -s nullglob
    script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
    matches=("$script_dir"/symbiot-gpt-agent_*_ubuntu"$VERSION_ID"_"$arch".deb)
    if [[ $PWD != "$script_dir" ]]; then
        matches+=("$PWD"/symbiot-gpt-agent_*_ubuntu"$VERSION_ID"_"$arch".deb)
    fi
    (( ${#matches[@]} == 1 )) || die "expected one Ubuntu $VERSION_ID $arch package beside the script or in the current directory; found ${#matches[@]} (or pass --deb FILE)"
    deb=${matches[0]}
fi
[[ -f $deb ]] || die "package not found: $deb"
deb=$(realpath -- "$deb")
if [[ $(basename -- "$deb") == *_ubuntu* ]]; then
    [[ $(basename -- "$deb") == *_ubuntu"$VERSION_ID"_"$arch".deb ]] || die 'release package does not match this Ubuntu version'
fi
[[ $(dpkg-deb --field "$deb" Package) == symbiot-gpt-agent ]] || die 'package identity is not symbiot-gpt-agent'
[[ $(dpkg-deb --field "$deb" Architecture) == "$arch" ]] || die 'package architecture does not match this PC'
package_version=$(dpkg-deb --field "$deb" Version)
installed_version=$(dpkg-query -W -f='${Version}' symbiot-gpt-agent 2>/dev/null || true)
ssh_installed=$(dpkg-query -W -f='${Status}' openssh-server 2>/dev/null || true)
if [[ $installed_version != "$package_version" || $ssh_installed != 'install ok installed' ]]; then
    printf 'Installing %s on Ubuntu %s (%s)\n' "$(basename -- "$deb")" "$VERSION_ID" "$arch"
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends openssh-server "$deb"
fi
printf '%s\n' "$key" | ssh-keygen -lf /dev/stdin >/dev/null || die 'SSH public key is invalid'

if ! getent passwd "$ssh_user" >/dev/null; then
    useradd -m -s /bin/bash "$ssh_user"
fi
usermod -aG symbiot-gpt "$ssh_user"
home_dir=$(getent passwd "$ssh_user" | cut -d: -f6)
[[ -n $home_dir && -d $home_dir ]] || die "SSH account $ssh_user has no home directory"
ssh_group=$(id -gn "$ssh_user")
[[ ! -L $home_dir/.ssh && ! -L $home_dir/.ssh/authorized_keys ]] || die 'SSH paths must not be symbolic links'
install -d -m 0700 -o "$ssh_user" -g "$ssh_group" "$home_dir/.ssh"
auth="$home_dir/.ssh/authorized_keys"
touch "$auth"
chown "$ssh_user:$ssh_group" "$auth"
chmod 0600 "$auth"
key_blob=$(printf '%s\n' "$key" | awk '{print $2}')
if ! awk -v blob="$key_blob" '$2 == blob { found=1 } END { exit !found }' "$auth"; then
    printf '%s\n' "$key" >> "$auth"
fi

if [[ -d /run/systemd/system ]]; then
    systemctl enable --now symbiot-gpt-agent.service ssh.service
else
    install -d -m 0750 -o root -g symbiot-gpt /run/symbiot-gpt
    install -d -m 0700 /var/lib/symbiot-gpt /var/lib/symbiot-gpt/workspace /var/lib/symbiot-gpt/geo
    if ! symbiot-gpt status >/dev/null 2>&1; then
        touch /var/log/symbiot-gpt.log
        chmod 0600 /var/log/symbiot-gpt.log
        (cd /usr/share/symbiot-gpt && \
            SYMBIOT_WORKSPACE=/var/lib/symbiot-gpt/workspace \
            SYMBIOT_GEO_DIR=/var/lib/symbiot-gpt/geo \
            nohup /usr/lib/symbiot-gpt/symbiotd --gpt >> /var/log/symbiot-gpt.log 2>&1 < /dev/null &)
    fi
    ssh-keygen -A
    install -d -m 0755 /run/sshd
    if [[ ! -s /run/sshd.pid ]] || ! kill -0 "$(cat /run/sshd.pid)" 2>/dev/null; then
        /usr/sbin/sshd
    fi
fi

ready=false
for (( attempt=0; attempt<30; attempt++ )); do
    if [[ -S /run/symbiot-gpt/symbiotd.sock ]] && symbiot-gpt status >/dev/null 2>&1; then
        ready=true
        break
    fi
    sleep 1
done
[[ $ready == true ]] || die 'Agent did not become ready in 30 seconds; check systemctl status symbiot-gpt-agent or /var/log/symbiot-gpt.log'
symbiot-gpt status

printf '\nSSH account: %s\nHost key fingerprint (verify through a trusted channel):\n' "$ssh_user"
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
printf '\nOn the main PC, after verifying the fingerprint and adding the host to known_hosts:\n'
printf "ssh -F /dev/null -o BatchMode=yes -o StrictHostKeyChecking=yes -p PORT %s@HOST 'id -nG; test -S /run/symbiot-gpt/symbiotd.sock && echo socket-ok'\n" "$ssh_user"
