import importlib.util
from pathlib import Path
import unittest
spec=importlib.util.spec_from_file_location('behavior_coverage',Path(__file__).with_name('coverage.py'))
c=importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)

class CoverageTests(unittest.TestCase):
    def test_binary_names_qualify_results_and_ignored_is_not_passing(self):
        log='''Running tests/alpha.rs (target/debug/deps/alpha-dead1234)
test same_name ... ok
Running tests/beta.rs (target/debug/deps/beta-aaff1234)
test same_name ... ignored
Running unittests src/lib.rs (target/debug/deps/symbiotd-abcd1234)
test module::test_name ... FAILED
'''
        self.assertEqual(c.rust_results(log),{'alpha::same_name':'passed','beta::same_name':'blocked','symbiotd::module::test_name':'failed'})

    def test_failed_suite_stale_sources_and_changed_reviews_never_count(self):
        binding={'id':'one','suite':'agent','tests':['alpha::one','alpha::two'],'review':'Both assertions reviewed.'}
        receipt={'source_hash':'abc','exit_code':0,'tests':{'alpha::one':'passed','alpha::two':'passed'},'bindings':{'one':c.binding_hash(binding)}}
        self.assertEqual(c.status(binding,receipt,'abc'),'passing')
        self.assertEqual(c.status(binding,receipt,'def'),'stale')
        receipt['exit_code']=1
        self.assertEqual(c.status(binding,receipt,'abc'),'unverified')
        receipt['exit_code']=0
        receipt['tests']['alpha::two']='blocked'
        self.assertEqual(c.status(binding,receipt,'abc'),'blocked')
        receipt['tests'].pop('alpha::two')
        self.assertEqual(c.status(binding,receipt,'abc'),'unverified')
        binding['review']='Claim changed'
        self.assertEqual(c.status(binding,receipt,'abc'),'stale')

    def test_catalog_has_all_documented_behaviors_and_fixed_denominator(self):
        catalog=c.load(c.CATALOG)['behaviors']
        c.validate(catalog,c.load(c.BINDINGS,{}))
        self.assertEqual(len(catalog),945)
        self.assertEqual(sum(b['planned'] for b in catalog),829)
        with self.assertRaises(ValueError): c.validate(catalog[:-1],{})
        with self.assertRaises(ValueError): c.validate(catalog,{'invented':{'suite':'agent','tests':['alpha::one'],'review':'No spec'}})

if __name__=='__main__':unittest.main()
