set -e
# $1 is 0 on erase, 1 on upgrade.
if [ "$1" = 0 ]; then
    systemctl stop symbiotd.service 2>/dev/null || true
    systemctl disable symbiotd.service 2>/dev/null || true
    if [ -x /usr/bin/symbiot ]; then
        /usr/bin/symbiot uninstall-cleanup || true
    fi
fi
exit 0
