"""Rootless checks of the GPT Agent maintainer-script upgrade and unwind paths.

The production scripts are copied with only their absolute filesystem roots
redirected into a temporary tree. systemctl is a stateful stub; tar is real.
"""
from pathlib import Path
import os
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).parent


class LifecycleFixture:
    def __init__(self, root: Path, active: bool, enabled: bool):
        self.root = root
        self.lib = root / "var/lib"
        self.state = self.lib / "symbiot-gpt"
        self.backups = root / "var/backups/symbiot-gpt"
        self.systemd = root / "run/systemd/system"
        self.bin = root / "bin"
        self.scripts = root / "scripts"
        for path in (self.state, self.systemd, self.bin, self.scripts):
            path.mkdir(parents=True, exist_ok=True)
        (self.state / "events.db").write_text("saved encrypted evidence")
        (self.state / "local.key").write_text("fixture-key")
        self.active = root / "active"
        self.enabled = root / "enabled"
        self.log = root / "systemctl.log"
        self.active.write_text("active" if active else "inactive")
        self.enabled.write_text("enabled" if enabled else "disabled")
        self._stub("systemctl", r'''#!/bin/sh
printf '%s\n' "$*" >> "$SERVICE_LOG"
case "$1" in
 is-active) [ "$(cat "$SERVICE_ACTIVE")" = active ] ;;
 is-enabled) [ "$(cat "$SERVICE_ENABLED")" = enabled ] ;;
 stop) printf 'inactive' > "$SERVICE_ACTIVE" ;;
 start) printf 'active' > "$SERVICE_ACTIVE" ;;
 enable) printf 'enabled' > "$SERVICE_ENABLED"; printf 'active' > "$SERVICE_ACTIVE" ;;
 disable) printf 'disabled' > "$SERVICE_ENABLED" ;;
 daemon-reload) exit 0 ;;
 *) exit 2 ;;
esac
''')
        self._stub("getent", "#!/bin/sh\nexit 0\n")
        self._stub("install", "#!/bin/sh\nfor last do :; done\nmkdir -p \"$last\"\n")
        self._stub("tar", "#!/bin/sh\nif [ \"$FAIL_TAR\" = 1 ]; then exit 1; fi\nexec /usr/bin/tar \"$@\"\n")
        for name in ("preinst", "postinst", "prerm", "postrm"):
            source = (SCRIPTS / name).read_text()
            source = (source.replace("/var/lib/symbiot-gpt", "@STATE@")
                     .replace("/var/backups/symbiot-gpt", "@BACKUPS@")
                     .replace("/run/systemd/system", "@SYSTEMD@")
                     .replace("/etc/symbiot-gpt", "@ETC@")
                     .replace("/var/lib", "@LIB@"))
            for key, value in {"@STATE@": self.state, "@BACKUPS@": self.backups,
                               "@SYSTEMD@": self.systemd, "@ETC@": root / "etc/symbiot-gpt",
                               "@LIB@": self.lib}.items():
                source = source.replace(key, str(value))
            (self.scripts / name).write_text(source)

    def _stub(self, name: str, content: str):
        path = self.bin / name
        path.write_text(content)
        path.chmod(0o755)

    def run(self, name: str, *args: str, fail_tar=False) -> subprocess.CompletedProcess:
        env = {**os.environ, "PATH": str(self.bin) + ":" + os.environ["PATH"],
               "SERVICE_LOG": str(self.log), "SERVICE_ACTIVE": str(self.active),
               "SERVICE_ENABLED": str(self.enabled), "FAIL_TAR": "1" if fail_tar else "0"}
        return subprocess.run(["/bin/sh", str(self.scripts / name), *args], env=env,
                              capture_output=True, text=True)

    def assert_ok(self, name: str, *args: str):
        result = self.run(name, *args)
        if result.returncode:
            raise AssertionError(f"{name} {args}: {result.stderr}")


class UpgradeLifecycleTests(unittest.TestCase):
    def test_upgrade_restores_running_state_without_enabling_a_disabled_service(self):
        for enabled in (True, False):
            with self.subTest(enabled=enabled), tempfile.TemporaryDirectory() as directory:
                f = LifecycleFixture(Path(directory), active=True, enabled=enabled)
                f.assert_ok("prerm", "upgrade", "0.2.0")
                self.assertEqual(f.active.read_text(), "inactive")
                self.assertEqual((f.state / ".upgrade-service-state").read_text().strip(), "active")
                self.assertEqual((f.state / ".upgrade-service-state").stat().st_mode & 0o777, 0o600)
                f.assert_ok("preinst", "upgrade", "0.1.0", "0.2.0")
                backups = list(f.backups.glob("*.tar"))
                self.assertEqual(len(backups), 1)
                result = subprocess.run(["/usr/bin/tar", "-tf", str(backups[0])],
                                        capture_output=True, text=True, check=True)
                self.assertIn("symbiot-gpt/events.db", result.stdout)
                self.assertIn("symbiot-gpt/local.key", result.stdout)
                self.assertEqual(backups[0].stat().st_mode & 0o777, 0o600)
                f.assert_ok("postinst", "configure", "0.1.0")
                self.assertEqual(f.active.read_text(), "active")
                self.assertEqual(f.enabled.read_text(), "enabled" if enabled else "disabled")
                self.assertFalse((f.state / ".upgrade-service-state").exists())
                self.assertEqual((f.state / "events.db").read_text(), "saved encrypted evidence")

    def test_inactive_service_stays_inactive_after_upgrade(self):
        with tempfile.TemporaryDirectory() as directory:
            f = LifecycleFixture(Path(directory), active=False, enabled=True)
            f.assert_ok("prerm", "upgrade", "0.2.0")
            f.assert_ok("preinst", "upgrade", "0.1.0", "0.2.0")
            f.assert_ok("postinst", "configure", "0.1.0")
            self.assertEqual(f.active.read_text(), "inactive")
            self.assertEqual(f.enabled.read_text(), "enabled")

    def test_failed_backup_unwinds_and_restarts_prior_running_service(self):
        with tempfile.TemporaryDirectory() as directory:
            f = LifecycleFixture(Path(directory), active=True, enabled=True)
            f.assert_ok("prerm", "upgrade", "0.2.0")
            failed = f.run("preinst", "upgrade", "0.1.0", "0.2.0", fail_tar=True)
            self.assertNotEqual(failed.returncode, 0)
            self.assertFalse(list(f.backups.glob("*.partial")))
            f.assert_ok("postrm", "abort-upgrade", "0.1.0", "0.2.0")
            self.assertEqual(f.active.read_text(), "active")
            self.assertFalse((f.state / ".upgrade-service-state").exists())
            self.assertEqual((f.state / "events.db").read_text(), "saved encrypted evidence")

    def test_old_package_without_marker_uses_enabled_state_for_first_upgrade(self):
        with tempfile.TemporaryDirectory() as directory:
            f = LifecycleFixture(Path(directory), active=False, enabled=True)
            f.assert_ok("preinst", "upgrade", "0.1.0", "0.2.0")
            self.assertEqual((f.state / ".upgrade-service-state").read_text().strip(), "active")
            f.assert_ok("postinst", "configure", "0.1.0")
            self.assertEqual(f.active.read_text(), "active")

    def test_fresh_install_enables_service_and_abort_postinst_recovers(self):
        with tempfile.TemporaryDirectory() as directory:
            f = LifecycleFixture(Path(directory), active=False, enabled=False)
            f.assert_ok("postinst", "configure")
            self.assertEqual(f.active.read_text(), "active")
            self.assertEqual(f.enabled.read_text(), "enabled")
            f.assert_ok("prerm", "upgrade", "0.2.0")
            f.assert_ok("postinst", "abort-upgrade", "0.2.0")
            self.assertEqual(f.active.read_text(), "active")


if __name__ == "__main__":
    unittest.main()
