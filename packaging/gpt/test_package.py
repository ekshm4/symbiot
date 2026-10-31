import importlib.util
from pathlib import Path
import tempfile
import unittest
spec=importlib.util.spec_from_file_location('gpt_package',Path(__file__).with_name('build.py'))
p=importlib.util.module_from_spec(spec);spec.loader.exec_module(p)
class PackageTests(unittest.TestCase):
 def test_standalone_files_have_only_the_gpt_installation_identity(self):
  root=p.ROOT
  with tempfile.TemporaryDirectory(dir=root/'target')as directory:
   stage=Path(directory);binaries=root/'agent/symbiotd/target/release'
   if not (binaries/'symbiotd').is_file():binaries=root/'agent/symbiotd/target/debug'
   helper=root/'app/coding-helper/target/release/symbiot-coding-helper'
   if not helper.is_file():helper=root/'app/coding-helper/target/debug/symbiot-coding-helper'
   p.stage(stage,binaries/'symbiotd',binaries/'symbiot','0.1.0+test','amd64',helper)
   files={str(f.relative_to(stage))for f in stage.rglob('*')if f.is_file()}
   self.assertNotIn('usr/bin/symbiotd',files);self.assertNotIn('usr/bin/symbiot',files)
   self.assertFalse(any('symbiotd.service' in f for f in files))
   wrapper=(stage/'usr/bin/symbiot-gpt').read_text();self.assertIn('--gpt --socket /run/symbiot-gpt/symbiotd.sock',wrapper)
   self.assertIn('usr/lib/symbiot-gpt/symbiotd',files)
   self.assertIn('usr/lib/symbiot-gpt/symbiot-coding-helper',files)
   self.assertIn('lib/systemd/system/symbiot-gpt-agent.service',files)
   self.assertFalse(any('tools/dev' in f or 'fixture' in f or 'node_modules' in f for f in files))
   control=(stage/'DEBIAN/control').read_text();self.assertIn('Package: symbiot-gpt-agent',control);self.assertIn('libc6 (>= ',control);self.assertNotIn('webkit',control.lower());self.assertIn('libssl',control);self.assertIn('libgcc-s1',control);self.assertNotIn(', systemd',control)
   unit=(stage/'lib/systemd/system/symbiot-gpt-agent.service').read_text();self.assertIn('/usr/lib/symbiot-gpt/symbiotd --gpt',unit)
   self.assertIn('RuntimeDirectory=symbiot-gpt',unit);self.assertIn('StateDirectory=symbiot-gpt',unit)
   for name in ['preinst','postinst','prerm','postrm']:
    text=(stage/('DEBIAN/'+name)).read_text();self.assertNotIn(' /var/lib/symbiot\n',text);self.assertNotIn('stop symbiotd',text)
   self.assertIn('tar -C /var/lib -cf',(stage/'DEBIAN/preinst').read_text())
if __name__=='__main__':unittest.main()
