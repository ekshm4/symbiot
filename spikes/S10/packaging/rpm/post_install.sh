set -e
getent group symbiot >/dev/null || groupadd --system symbiot
if [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
    usermod -aG symbiot "$SUDO_USER" >/dev/null 2>&1 || true
fi
mkdir -p /etc/symbiot /var/lib/symbiot /run/symbiot
chmod 0700 /var/lib/symbiot
chgrp symbiot /run/symbiot 2>/dev/null || true
chmod 0750 /run/symbiot 2>/dev/null || true
systemctl daemon-reload || true
systemctl enable --now symbiotd.service
exit 0
