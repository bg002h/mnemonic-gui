"""Check the picture list without changing the real tutorial corpus."""
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

from PIL import Image


class RepackPictures(unittest.TestCase):
    def test_new_and_tracked_pictures_are_counted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            pictures = root / "tests/snapshots/tutorial"
            pictures.mkdir(parents=True)
            scripts = root / "scripts"
            scripts.mkdir()
            script = pathlib.Path(__file__).with_name("repack-tutorial-pictures.py")
            shutil.copy(script, scripts)
            for name in ("old", "new picture"):
                Image.new("RGB", (2, 2)).save(pictures / f"{name}.png")
            subprocess.run(["git", "add", "tests/snapshots/tutorial/old.png"], cwd=root, check=True)
            summary = subprocess.check_output([sys.executable, scripts / script.name], cwd=root, text=True)
            self.assertTrue(summary.startswith("2 pictures,"), summary)


if __name__ == "__main__":
    unittest.main()
