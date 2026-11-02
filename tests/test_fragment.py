"""The reusable Mayor fragment carries the pack's coordination contract."""

from pathlib import Path
import shlex
import unittest


ROOT = Path(__file__).resolve().parents[1]
FRAGMENT = ROOT / "template-fragments/weforge-method-mayor.template.md"


class FragmentTest(unittest.TestCase):
    def read_fragment(self):
        self.assertTrue(FRAGMENT.is_file(), "the Mayor's fragment is missing")
        return FRAGMENT.read_text()

    def test_the_fragment_is_a_named_template(self):
        text = self.read_fragment().strip()
        self.assertTrue(text.startswith('{{ define "weforge-method-mayor" -}}'))
        self.assertTrue(text.endswith("{{- end }}"))

    def test_the_fragment_names_the_mayors_duties(self):
        text = " ".join(self.read_fragment().split())
        # Ignore the global city selector when checking command names.
        commands = text.replace("gc --city <city>", "gc")
        for duty in (
            "build-from-convoy", "gc ready --json", "gc bd --rig <rig>",
            "mail", "human", "P1", "priority order", "city's scope",
            "topology", "predecessor", "unslung", "running", "expired claim",
            "start", "prime", "briefing", "no state of your own",
            "worked by hand", "operator's word", "register", "before slinging",
            "friction notes", "Write no code", "No parent or blocking edge",
        ):
            with self.subTest(duty=duty):
                self.assertIn(duty, commands)

    def test_convoy_commands_name_the_city_and_keep_delivery_enabled(self):
        text = self.read_fragment().replace("\\\n", " ")
        commands = [shlex.split(line) for line in text.splitlines()
                    if line.startswith("gc ")]
        self.assertTrue(commands, "the Mayor needs runnable command examples")
        for command in commands:
            self.assertEqual(command[:3], ["gc", "--city", "<city>"])
        self.assertIn([
            "gc", "--city", "<city>", "convoy", "--rig", "<rig>",
            "create", "--json", "<slug>", "<first-task>",
        ], commands)
        self.assertIn([
            "gc", "--city", "<city>", "convoy", "--rig", "<rig>",
            "add", "<convoy>", "<next-task>",
        ], commands)
        sling, = [command for command in commands if command[3] == "sling"]
        self.assertEqual(sling[3:8], [
            "sling", "<rig>/gc.run-operator", "<convoy>", "--on", "build-from-convoy",
        ])
        self.assertEqual(sling[8::2], ["--var"] * 7)
        self.assertEqual(set(sling[9::2]), {
            "artifact_root=docs/superpowers/builds/<slug>/",
            "requirements_path=docs/superpowers/builds/<slug>/requirements.md",
            "plan_path=docs/superpowers/builds/<slug>/implementation-plan.md",
            "decomposition_path=docs/superpowers/builds/<slug>/tasks.md",
            "interaction_mode=autonomous", "push=true", "open_pr=true",
        })

    def test_the_mayor_closes_a_completed_change_and_recommends_the_next(self):
        text = " ".join(self.read_fragment().split())
        for duty in (
            "every part listed in the change's brief is closed",
            "completion condition", "recorded merges", "close the epic",
            "with that evidence", "recommend the next change", "briefing",
        ):
            with self.subTest(duty=duty):
                self.assertIn(duty, text)

    def test_the_fragment_keeps_forge_operations_behind_the_contract(self):
        text = self.read_fragment()
        self.assertIn("assets/scripts/forge", text)
        self.assertNotRegex(text, r"\b(?:rad|gh)\s|refs/|git push")
        self.assertNotIn("gascity-pilot", text)
        self.assertNotRegex(text, r"\b(?:wf|wc)-[a-z0-9]+\b")


if __name__ == "__main__":
    unittest.main()
