# Installing Symbiot

## What you need

- A Linux machine with **kernel 5.15 or newer**. Symbiot refuses to start on
  anything older and tells you why, rather than attaching to the kernel and
  silently seeing nothing.
- **Debian 12 / Ubuntu 22.04 or newer**, or a compatible distribution. These
  are the two the packaging has been tested on.
- Root, once, to install the service.

Check your kernel:

    uname -r

## Install

    sudo apt install ./symbiot_0.1.0_amd64.deb

That does four things:

1. Installs the Agent as a systemd service and the `symbiot` command.
2. Creates a `symbiot` group. Anything that talks to the Agent must be in it.
3. Creates `/var/lib/symbiot/` with a storage key readable only by root.
4. Starts the service.

## Let yourself talk to it

The Agent's socket is readable only by root and the `symbiot` group, so you
need to be in that group:

    sudo usermod -aG symbiot $USER

**Log out and back in** for that to take effect — group membership is read at
login. Then check:

    symbiot status

You should see a line beginning `protecting this machine`. If you instead see
"permission denied", the group change has not taken effect yet.

## If it does not start

    symbiot doctor

That checks the things that actually go wrong: the kernel version, whether
tracing is available, whether the service is running, whether your user is in
the group, and whether the socket is where it should be. It prints a fix for
each problem rather than a status code.

The service's own log:

    sudo journalctl -u symbiotd -n 50

## Uninstall

    sudo apt remove symbiot

That leaves your data in `/var/lib/symbiot/`. To remove it too:

    sudo apt purge symbiot

Purge deletes the event history and the storage key. There is no recovery
afterwards, which is the point.
