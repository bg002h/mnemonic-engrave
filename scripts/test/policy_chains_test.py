"""Offline controls for the policy harness. No CLI, Core or device."""
import importlib.util
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock

spec = importlib.util.spec_from_file_location(
    "policy_diff", Path(__file__).resolve().parents[1] / "policy-differential.py")
pd = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = pd
spec.loader.exec_module(pd)

ADDRESS = "tb1q9u62588spffmq4dzjxsr5l297znf3z6j5p2688"


class Chains(unittest.TestCase):
    def compare(self, template, device):
        h = object.__new__(pd.Harness)
        h.indices = [0]
        h.runner = object.__new__(pd.Runner)
        h.runner.indices = h.indices
        h.runner.compose = Mock(return_value=({"template_with_origins": template}, False))
        h.runner.encode = Mock(return_value=(["md1fixture"], False))
        h.runner._md = Mock(return_value=(0, ADDRESS, ""))
        h.device = Mock(available=True)
        h.core = Mock(enabled=True)
        h.core.derive.return_value = [ADDRESS]
        result = h.finish(h.prepare("fixture", None), dict(ok=True, **device))
        requested = [args[0][0][-1] for args in h.runner._md.call_args_list
                     if args[0][0][0] == "descriptor"]
        return result, requested

    def test_only_regtest_addresses_allow_fixture_coin_type(self):
        runner = object.__new__(pd.Runner)
        runner.indices = [0]
        runner._md = Mock(return_value=(0, ADDRESS, ""))
        for network in ["regtest", "signet", "mainnet"]:
            runner._md.reset_mock()
            runner.addresses(["fixture"], network, ("receive", "change"))
            self.assertEqual(runner._md.call_count, 2)
            for call in runner._md.call_args_list:
                argv = call.args[0]
                self.assertEqual(argv.count("--accept-coin-type-mismatch"),
                                 int(network == "regtest"))

    def test_only_receive(self):
        result, requested = self.compare("wsh(pk(@0/84'/1'/0'/0/*))", {"receive": [ADDRESS]})
        self.assertEqual(requested, ["0"])
        self.assertEqual(result.rust_regtest, {"receive": [ADDRESS]})
        self.assertEqual(result.findings, [])

    def test_receive_is_still_compared(self):
        other = "tb1qkwgskuzmmwwvqajnyr7yp9hgvh5y45kg8wvdmd"
        result, _ = self.compare("wsh(pk(@0/0/*))", {"receive": [other]})
        self.assertIn("ADDRESS_MISMATCH", [f.kind for f in result.findings])

    def test_unknown_or_mixed_inputs_keep_both_checks(self):
        for template in ["", "wpkh(@0/**)", "wsh(multi(1,@0/0/*,@1/<0;1>/*))"]:
            result, requested = self.compare(template, {"receive": [ADDRESS], "change": [ADDRESS]})
            self.assertEqual(requested, ["0", "1"])
            self.assertEqual(result.findings, [])

    def test_change_must_not_vanish_or_appear(self):
        for template, device in [
            ("wsh(pk(@0/<0;1>/*))", {"receive": [ADDRESS]}),
            ("wsh(multi(1,@0/0/*,@1/<0;1>/*))", {"receive": [ADDRESS]}),
            ("wsh(pk(@0/0/*))", {"receive": [ADDRESS], "change": [ADDRESS]}),
        ]:
            result, _ = self.compare(template, device)
            self.assertIn("DEVICE_CONTRACT", [f.kind for f in result.findings])


if __name__ == "__main__":
    unittest.main()
