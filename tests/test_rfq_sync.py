import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from test_swap_codegen import codegen, sync


WIRE = '''
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureReason {
    NoRoute,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct TailChannelSnapshot {
    #[serde(with = "decimal")]
    pub outbound_msat: u64,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RfqFailureDetails {
    ChannelCapacity {
        #[serde(default, with = "decimal_option", skip_serializing_if = "Option::is_none")]
        required_rgb: Option<u64>,
        channels: Vec<TailChannelSnapshot>,
        reason: FailureReason,
    },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct FailureBody {
    pub implementation_only: DomainType,
}
impl FailureBody { fn implementation_only() {} }
mod decimal { }
mod decimal_option { }
'''


class RfqSyncTests(unittest.TestCase):
    def sources(self):
        dto = sync.DtoSource(Path('crates/node-http/src/dto/rfq.rs'), Path('src/dto/rfq.rs'), '''
use super::serde_u64_decimal_string;
pub struct RfqErrorDto {
    #[schema(value_type = Option<Object>)]
    pub details: Option<application::rfq::RfqFailureDetails>,
}
''')
        module = sync.DtoSource(Path('crates/node-http/src/dto/mod.rs'), Path('src/dto/mod.rs'), '')
        return dto, module

    def document(self):
        data = {'paths': {}, 'components': {'schemas': {
            name: {'properties': {'details': {'type': 'object', 'description': 'Local diagnostics'}}}
            for name in ('RfqErrorDto', 'RfqFailureDto')
        }}}
        return sync.OpenApiDocument(json.dumps(data), data)

    def test_sync_mirrors_only_wire_types_and_enriches_both_detail_fields(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / sync.RfqDiagnosticsPass.SOURCE
            path.parent.mkdir(parents=True)
            path.write_text(WIRE)
            sources, document = sync.RfqDiagnosticsPass(root).run(self.sources(), self.document())
            wire = sources[-1].content
            self.assertNotIn('FailureBody', wire)
            self.assertNotIn('DomainType', wire)
            self.assertNotIn('implementation_only', wire)
            self.assertIn('mod decimal_option', wire)
            self.assertIn('#[schema(value_type = Option<String>)]', wire)
            self.assertIn('#[non_exhaustive]\npub struct TailChannelSnapshot', wire)
            self.assertNotIn('application::', sources[0].content)
            self.assertNotIn('Option<Object>', sources[0].content)
            self.assertIn('mod rfq_diagnostics;', sources[1].content)
            schemas = document.data['components']['schemas']
            for name in ('RfqErrorDto', 'RfqFailureDto'):
                details = schemas[name]['properties']['details']
                self.assertIn({'$ref': '#/components/schemas/RfqFailureDetails'}, details['oneOf'])
                self.assertEqual(details['description'], 'Local diagnostics')
            field = schemas['RfqFailureDetails']['oneOf'][0]['properties']['required_rgb']
            self.assertEqual(field, {'type': 'string', 'pattern': '^[0-9]+$'})
            structs, enums = codegen.parse_rust_dtos(wire.splitlines())
            types = codegen.render_ts_types(structs, enums)
            self.assertIn('"required_rgb"?: U64String', types)

    def test_missing_diagnostic_types_or_codecs_fail_before_install(self):
        for invalid in (WIRE.replace('pub enum FailureReason', 'enum FailureReason'),
                        WIRE.replace('mod decimal {', 'mod changed_codec {')):
            with self.subTest(), TemporaryDirectory() as directory:
                root = Path(directory)
                path = root / sync.RfqDiagnosticsPass.SOURCE
                path.parent.mkdir(parents=True)
                path.write_text(invalid)
                with self.assertRaises(RuntimeError):
                    sync.RfqDiagnosticsPass(root).run(self.sources(), self.document())

    def test_exported_contract_has_all_diagnostics_and_rational_rate_fields(self):
        schemas = json.loads((sync.ROOT / 'generated/spec/openapi.json').read_text())['components']['schemas']
        variants = schemas['RfqFailureDetails']['oneOf']
        self.assertEqual({v['properties']['kind']['const'] for v in variants}, {
            'tail_route_unavailable', 'channel_capacity', 'ceiling_exceeded', 'phase_transition',
        })
        self.assertIn('no_route', schemas['FailureReason']['enum'])
        rate = schemas['RfqAssetQuoteRateDto']
        self.assertEqual(set(rate['properties']), {'base_rgb_units', 'buy_msat', 'sell_msat'})
        self.assertEqual(rate['properties']['base_rgb_units']['type'], 'string')
        self.assertNotIn('default_rate', schemas['RfqMakerPolicyDto']['properties'])
        self.assertIn('last_failure', schemas['RfqExecutionDto']['properties'])
        self.assertNotIn('last_error', schemas['RfqExecutionDto']['properties'])
