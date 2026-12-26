import unittest

from ps2.port import instruction


class EmotionEngineTests(unittest.TestCase):
    def test_llvm_encodings_match_r5900_assembler(self):
        # Expected words from mips64r5900el-ps2-elf-as in PS2DEV 2.0.0.
        for mips, r5900 in [
            (0x46005204, 0x460A0204),  # sqrt.s $f8, $f10
            (0x4600520D, 0x46005224),  # cvt.w.s $f8, $f10
            (0x46041031, 0x46041030),  # c.f.s $f2, $f4
            (0x46041035, 0x46041034),  # c.lt.s $f2, $f4
            (0x46041037, 0x46041036),  # c.le.s $f2, $f4
        ]:
            with self.subTest(word=hex(mips)):
                self.assertEqual(instruction(mips), r5900)

    def test_rejects_unlowered_atomics_and_unknown_float_instructions(self):
        for word in (0xC0820000, 0xE0820000, 0x4600520F):
            with self.subTest(word=hex(word)), self.assertRaises(ValueError):
                instruction(word)
