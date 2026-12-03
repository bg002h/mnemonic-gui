"""Pure tests of measured_clis.py (no binaries): the explicit measured-CLIs list (GUI tabs spec
section 5 item 2). Fixtures stand in for mr/mt/me, which are not pinned. Run: python3 test_measured_clis.py"""
import json, os, tempfile, unittest
import measured_clis as M

HERE = os.path.dirname(os.path.abspath(__file__))
FOUR = ["mnemonic", "md", "ms", "mk"]
PINS4 = {c: "t" for c in FOUR}
SECRET4 = {"mnemonic", "ms"}


class MeasuredClis(unittest.TestCase):
    def test_committed_policy_measures_the_four_plus_mt_and_me(self):
        measured, unmeasured = M.load_policy(os.path.join(HERE, "channel_policy.json"))
        self.assertEqual(measured, FOUR + ["mt", "me"])
        self.assertEqual(unmeasured, ["mr"])

    def test_committed_pins_pass(self):
        measured, unmeasured = M.load_policy(os.path.join(HERE, "channel_policy.json"))
        pins = M.load_pins(os.path.join(HERE, "..", "..", "..", "pinned-upstream.toml"))
        secret = M.secret_clis(open(os.path.join(HERE, "secret_sources.txt")).read())
        self.assertEqual(M.check(pins, measured, unmeasured, secret), [])

    def test_secret_clis_first_token(self):
        self.assertEqual(M.secret_clis("mnemonic addresses --from phrase=\nms combine <shares>\n\n"), {"mnemonic", "ms"})

    def test_unmeasured_without_secret_source_passes_and_is_named(self):
        pins = dict(PINS4, mr="t")
        self.assertEqual(M.check(pins, FOUR, ["mr"], SECRET4), [])
        self.assertEqual(M.unmeasured_note(pins, ["mr"], SECRET4), "note: pinned but not measured (no secret source): mr")

    def test_no_note_when_nothing_unmeasured(self):
        self.assertIsNone(M.unmeasured_note(PINS4, [], SECRET4))

    def test_unmeasured_with_secret_source_fails_naming_it(self):
        pins = dict(PINS4, mt="t")
        fails = M.check(pins, FOUR, ["mt"], SECRET4 | {"mt"})
        self.assertEqual(fails, ["measured: pinned CLI mt has a secret source but is not in measured_clis"])

    def test_pinned_in_neither_list_fails_naming_it(self):
        pins = dict(PINS4, mr="t")
        self.assertEqual(M.check(pins, FOUR, [], SECRET4),
                         ["measured: pinned CLI mr is in neither measured_clis nor unmeasured_clis"])

    def test_measured_but_not_pinned_fails(self):
        pins = {c: "t" for c in FOUR[:3]}
        self.assertEqual(M.check(pins, FOUR, [], SECRET4),
                         ["measured: CLI mk is in measured_clis but not pinned"])

    def test_listed_in_both_fails(self):
        self.assertEqual(M.check(PINS4, FOUR, ["md"], SECRET4),
                         ["measured: CLI md is in both measured_clis and unmeasured_clis"])

    def test_unmeasured_but_not_pinned_fails(self):
        self.assertEqual(M.check(PINS4, FOUR, ["mr"], SECRET4),
                         ["measured: CLI mr is in unmeasured_clis but not pinned"])

    def test_pinned_secret_cli_measured_passes(self):
        pins = dict(PINS4, mt="t")
        self.assertEqual(M.check(pins, FOUR + ["mt"], [], SECRET4 | {"mt"}), [])

    def _schema_dir(self, files):
        d = tempfile.mkdtemp()
        for name, text in files.items():
            open(os.path.join(d, name), "w").write(text)
        return d

    def test_schema_secret_clis_reads_flag_positional_and_stdin_secret(self):
        d = self._schema_dir({
            "mt.rs": "FlagSchema { name: \"x\", secret: true },",
            "me.rs": "SubcommandSchema { name: \"ndef\", stdin_secret: true },",
            "clean.rs": "secret: false, stdin_secret: false,",
            "mod.rs": "secret: true", "nodes.rs": "secret: true", "archetypes.rs": "secret: true"})
        self.assertEqual(M.schema_secret_clis(d), {"mt", "me"})

    def test_unmeasured_cli_with_secret_flags_in_schema_is_red(self):
        d = self._schema_dir({"mt.rs": "secret: true,"})
        secret = SECRET4 | M.schema_secret_clis(d)
        self.assertEqual(M.check(dict(PINS4, mt="t"), FOUR, ["mt"], secret),
                         ["measured: pinned CLI mt has a secret source but is not in measured_clis"])

    def test_unmeasured_cli_with_only_stdin_secret_is_red(self):
        d = self._schema_dir({"me.rs": "stdin_secret: true,"})
        secret = SECRET4 | M.schema_secret_clis(d)
        self.assertEqual(M.check(dict(PINS4, me="t"), FOUR, ["me"], secret),
                         ["measured: pinned CLI me has a secret source but is not in measured_clis"])

    def test_clean_schema_dir_adds_no_secret_cli(self):
        d = self._schema_dir({"mr.rs": "secret: false,"})
        self.assertEqual(M.schema_secret_clis(d), set())

    def test_committed_schema_secret_clis_are_measured(self):
        measured, _ = M.load_policy(os.path.join(HERE, "channel_policy.json"))
        self.assertLessEqual(M.schema_secret_clis(os.path.join(HERE, "..", "..", "..", "src", "schema")), set(measured))

    def test_all_secret_clis_unions_schema_and_sources(self):
        d = self._schema_dir({"mt.rs": "secret: true,"})
        self.assertEqual(M.all_secret_clis(d, "ms x\nmd y\n"), {"mt", "ms", "md"})
        self.assertEqual(M.all_secret_clis(d, ""), {"mt"})
        self.assertIn("measured_clis.all_secret_clis(", open(os.path.join(HERE, "regen_check.py")).read())

    def test_identity_clis_are_the_pinned_measured_ones(self):
        self.assertEqual(M.identity_clis({"a": "t", "b": "t", "mr": "t"}, ["a", "b"]), ["a", "b"])
        self.assertEqual(M.identity_clis({"a": "t"}, ["a", "zz"]), ["a"])

    def test_note_omits_secret_bearing_clis(self):
        pins = {"mr": "t", "mt": "t"}
        self.assertEqual(M.unmeasured_note(pins, ["mr", "mt"], {"mt"}),
                         "note: pinned but not measured (no secret source): mr")
        self.assertIsNone(M.unmeasured_note(pins, ["mt"], {"mt"}))


if __name__ == "__main__":
    unittest.main()
