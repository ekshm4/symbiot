set -e
# rpm has no purge: erase removes data, an upgrade keeps it.
if [ "$1" = 0 ]; then
    rm -rf /var/lib/symbiot /etc/symbiot
    if getent group symbiot >/dev/null; then groupdel symbiot >/dev/null 2>&1 || true; fi
    systemctl daemon-reload 2>/dev/null || true
fi
exit 0
