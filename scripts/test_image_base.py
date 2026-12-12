# SPDX-License-Identifier: MIT

import unittest
from unittest.mock import Mock, patch

from image_base import build_base, ensure_base, verify_image
from image_inputs import image_key


def valid_image():
    return {"Id": "sha256:" + "a" * 64, "Os": "linux", "Architecture": "amd64",
            "Config": {"Labels": {"org.strata.test.inputs": image_key()}, "Env": ["RUSTUP_HOME=/opt/rustup"]}}


class LocalBaseTests(unittest.TestCase):
    def test_ensure_base_reuse_pull_and_rejections(self):
        # Cached local base needs no pull/build or dependency_key recalculation.
        with patch("image_base.inspect", return_value=valid_image()), \
             patch("image_base.dependency_key", side_effect=AssertionError("must reuse")), \
             patch("image_base.subprocess.run") as run:
            self.assertEqual(ensure_base("podman"), valid_image()["Id"])
        run.assert_not_called()

        # Cached registry reference tags without network; missing base pulls, verifies, and tags.
        with patch("image_base.inspect", side_effect=[None, valid_image()]), \
             patch("image_base.subprocess.run", return_value=Mock(returncode=0)) as run:
            ensure_base("podman")
        self.assertEqual(run.call_args.args[0][:2], ["podman", "tag"])

        with patch.dict("os.environ", clear=True), \
             patch("image_base.inspect", side_effect=[None, None, valid_image()]), \
             patch("image_base.subprocess.run", return_value=Mock(returncode=0)) as run, patch("builtins.print"):
            ensure_base("podman")
        self.assertEqual([c.args[0][1] for c in run.call_args_list], ["pull", "tag"])
        self.assertEqual(run.call_args_list[0].args[0][-1],
                         f"ghcr.io/shuv1337/tome-test-image:base-{image_key()}-linux-amd64-1001-1001")

        # Missing publication never silently builds; wrong provenance or runtime-only image fails closed.
        for env, repo in [
            ({}, "shuv1337/tome"),
            ({"STRATA_TEST_IMAGE_REPOSITORY": "example/tome"}, "example/tome"),
        ]:
            with self.subTest(repo=repo), patch.dict("os.environ", env, clear=True), \
                 patch("image_base.inspect", return_value=None), \
                 patch("image_base.subprocess.run", return_value=Mock(returncode=1)) as run, \
                 patch("builtins.print"):
                with self.assertRaisesRegex(ValueError, "published base unavailable") as error:
                    ensure_base("podman")
                self.assertEqual([c.args[0][1] for c in run.call_args_list], ["pull"])
                remote = f"ghcr.io/{repo}-test-image:base-{image_key()}-linux-amd64-1001-1001"
                self.assertEqual(run.call_args.args[0][-1], remote)
                message = str(error.exception)
                self.assertIn(remote, message)
                self.assertIn("python3 scripts/image_base.py build", message)
                if env:
                    self.assertNotIn("strata-next", message)
                    self.assertIn("trusted branch", message)
                else:
                    self.assertIn("gh workflow run test-image.yml --repo shuv1337/tome --ref strata-next", message)

        bad = valid_image()
        bad["Config"]["Labels"]["org.strata.test.inputs"] = "wrong"
        with patch("image_base.inspect", return_value=bad), patch("image_base.subprocess.run") as run, \
             self.assertRaisesRegex(ValueError, "input labels"):
            ensure_base("podman")
        run.assert_not_called()

        rt = valid_image()
        rt["Config"]["Env"] = []
        with self.assertRaisesRegex(ValueError, "runtime-only"):
            verify_image(rt, image_key())

    def test_explicit_build_uses_pinned_recipe_and_current_account_ids(self):
        with patch("image_base.os.getuid", return_value=1234), patch("image_base.os.getgid", return_value=5678), \
             patch("image_base.subprocess.run", return_value=Mock(returncode=0)) as run, \
             patch("image_base.inspect", return_value=valid_image()):
            build_base("podman")
        cmd = run.call_args.args[0]
        self.assertEqual(cmd[:2], ["podman", "build"])
        self.assertTrue({"TEST_UID=1234", "TEST_GID=5678", "org.strata.test.inputs=" + image_key()} <= set(cmd))
        self.assertEqual(cmd[cmd.index("--target") + 1], "dependencies")


if __name__ == "__main__":
    unittest.main()
