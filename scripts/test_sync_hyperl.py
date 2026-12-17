import json
import unittest
from sync_hyperl import ROOT, PORT, FILES, REVIEW, check, update, sha


class SyncTests(unittest.TestCase):
    def setUp(self):
        self.read = lambda k: (ROOT / k).read_bytes()
        self.port = check(self.read)
        self.new = 'ab' * 20
        self.src = {p: self.read(k) for p, k in FILES.items()}
        for k in REVIEW:
            if k not in self.src:
                self.src[k] = b'reviewed'
                self.port['native']['reviewed'][k] = sha(self.src[k])

    def read_local(self, path):
        return json.dumps(self.port).encode() if path == PORT else self.read(path)

    def git(self, *args):
        if args[0] == 'merge-base':
            return b''
        if args[0] == 'ls-tree':
            return b'100644 blob '
        b = self.src[args[-1].split(':')[1]]
        return str(len(b)).encode() if args[1] == '-s' else b

    def test_no_churn_and_update(self):
        self.assertEqual(update(self.read_local, self.git, self.new), {})
        self.src['native/engine.c'] += b'\n'
        changed = update(self.read_local, self.git, self.new)
        self.assertEqual(check(changed.__getitem__)['native']['revision'], self.new)

    def test_refuse_drift_and_abi_change(self):
        self.src['native/include/hyperl.h'] += b'\n'
        with self.assertRaisesRegex(ValueError, 'Review upstream'):
            update(self.read_local, self.git, self.new)
        self.port['native']['hashes'][FILES['native/engine.c']] = 'bad'
        with self.assertRaisesRegex(ValueError, 'Local change'):
            update(self.read_local, self.git, self.new)


if __name__ == '__main__':
    unittest.main()
