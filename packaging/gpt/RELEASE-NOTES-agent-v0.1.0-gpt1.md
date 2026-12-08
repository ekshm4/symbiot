Private prerelease of the standalone Symbiot GPT Agent, built from the release tag's source commit.

Assets: `install-agent.sh` and separate amd64 Debian packages for Ubuntu 20.04, 22.04, 24.04, and 26.04. Select the package matching `/etc/os-release`; these packages are not interchangeable across Ubuntu versions. Each package includes an unprivileged SSH coding helper for remote project work.

The installer configures one trusted SSH account and starts the Agent and OpenSSH on a systemd host or in a container. It opens no Agent TCP port and changes no firewall rule. Membership in `symbiot-gpt` gives owner-level Agent access, including action confirmations.

Release checks: each package must build on its named Ubuntu version, then pass installation, rerun, Agent status, Unix socket, strict-key SSH, Agent relay, coding helper and login shell checks in a fresh matching container. Physical hosts, privileged eBPF capture and other Linux distributions remain unverified.

See `docs/standalone-agent.md` for private-release download and connection steps.
