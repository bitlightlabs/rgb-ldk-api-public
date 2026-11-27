import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from test_swap_codegen import codegen, sync


class RfqCodegenTests(unittest.TestCase):
    def test_nested_map_fields_and_enum_variants_keep_generic_commas(self):
        structs, enums = codegen.parse_rust_dtos([
            'pub struct Policy {',
            '#[serde(default)]',
            'pub asset_rates: BTreeMap<String, HashMap<String, Vec<Rate>>>,',
            'pub fallback: Option<BTreeMap<String, Rate>>,',
            'pub nullable_rates: HashMap<String, Option<Rate>>,',
            '}',
            'pub enum Update {',
            '    Rates { rates: HashMap<String, Rate>, enabled: bool },',
            '}',
        ])
        types = codegen.render_ts_types(structs, enums)
        self.assertIn('asset_rates?: Record<string, Record<string, Rate[]>>', types)
        self.assertIn('fallback?: Record<string, Rate> | null', types)
        self.assertIn('nullable_rates: Record<string, Rate | null>', types)
        self.assertIn('rates: Record<string, Rate>', types)
        self.assertIn('enabled: boolean', types)
        schema = codegen.schema_for_struct(structs[0])
        self.assertEqual(schema['properties']['asset_rates']['additionalProperties']['additionalProperties'],
                         {'type': 'array', 'items': {'$ref': '#/components/schemas/Rate'}})
        with self.assertRaises(SystemExit):
            codegen.split_rust_fields('rates: BTreeMap<String, Rate')

    def test_sync_skips_test_sources_and_strips_builder_dependencies_and_exports(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'Cargo.toml').write_text('[package]\nversion = "1.0.0"\n')
            dto = root / 'crates/node-http/src/dto'
            dto.mkdir(parents=True)
            (dto / 'rfq_tests.rs').write_text('compile_error!("upstream test");')
            (dto / 'mod.rs').write_text('pub use rfq::{Request, RequestBuilder};\n#[cfg(test)]\nmod rfq_tests;')
            (dto / 'rfq.rs').write_text('''use derive_builder::Builder;
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[builder(pattern = "owned", build_fn(error = "application::rfq::RfqError"))]
#[builder_struct_attr(non_exhaustive)]
pub struct Request { pub amount: u64 }
impl Request {
    /// Construct.
    pub fn builder() -> RequestBuilder { RequestBuilder::default() }
}
impl Request { pub fn amount(&self) -> u64 { self.amount } }
''')
            sources = sync.ReadNodeSourcesPass(root).run()
            self.assertEqual(len(sources.dtos), 2)
            stripped = sync.StripDomainAdaptersPass().run(sources.dtos)
            text = '\n'.join(source.content for source in stripped)
            self.assertNotIn('Builder', text)
            self.assertNotIn('builder', text)
            self.assertNotIn('rfq_tests', text)
            self.assertIn('serde::Serialize', text)
            self.assertIn('pub fn amount', text)

    def test_exported_rfq_operations_keep_put_queries_and_cursor_header(self):
        document = json.loads((sync.ROOT / 'generated/spec/openapi.json').read_text())
        paths = {path: methods for path, methods in document['paths'].items() if path.startswith('/rfq/')}
        self.assertEqual(sum(len(methods) for methods in paths.values()), 16)
        self.assertIn('put', paths['/rfq/maker/policy'])
        listing = paths['/rfq/executions']['get']
        self.assertEqual({p['name'] for p in listing['parameters']},
                         {'direction', 'local_role', 'phase', 'payment_hash', 'limit', 'cursor'})
        self.assertIn('X-Next-Cursor', listing['description'])
        self.assertEqual(listing['responses']['200']['content']['application/json']['schema']['type'], 'array')
