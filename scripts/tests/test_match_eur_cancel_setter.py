import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from scripts import match_eur_cancel_setter as match


class MatchingComparisonTests(unittest.TestCase):
    def test_thumb_call_target_in_both_directions(self):
        # Invented calls: PC+8 and a self-call, respectively.
        self.assertEqual(match.thumb_bl_target(bytes.fromhex('00f002f8'), 0, 0x1000), 0x1008)
        self.assertEqual(match.thumb_bl_target(bytes.fromhex('fff7feff'), 0, 0x1000), 0x1000)
        with self.assertRaises(ValueError):
            match.thumb_bl_target(bytes.fromhex('00f00200'), 0, 0x1000)
        with self.assertRaises(ValueError):
            match.thumb_bl_target(bytes.fromhex('00f0'), 0, 0x1000)

    def test_thumb_literal_target_uses_aligned_pc(self):
        self.assertEqual(match.thumb_literal_target(bytes.fromhex('0048'), 0, 0x1002), 0x1004)
        self.assertEqual(match.thumb_literal_target(bytes.fromhex('0148'), 0, 0x1000), 0x1008)
        for data, offset, address in ((bytes.fromhex('00f0'), 0, 0x1000),
                                      (bytes.fromhex('0048'), 1, 0x1000),
                                      (bytes.fromhex('0048'), 0, 0x1001)):
            with self.subTest(data=data, offset=offset, address=address), self.assertRaises(ValueError):
                match.thumb_literal_target(data, offset, address)

    def test_leaf_rejects_an_undeclared_direct_call(self):
        plain = match.Routine(match.ROOT / 'unused.c', 0x1000, 8, None, None,
                              'selected', None)
        with_pool = match.Routine(match.ROOT / 'unused.c', 0x1000, 8, None, None,
                                  'selected', None,
                                  literals=(match.Literal(0x1000, 0x1008, 0, 'pool'),))
        for spec in (plain, with_pool):
            with self.subTest(literal_pool=bool(spec.literals)):
                match.require_call_free_leaf(bytes.fromhex('c046c046c0467047'), spec)
                with self.assertRaisesRegex(ValueError, 'Undeclared Thumb call'):
                    match.require_call_free_leaf(bytes.fromhex('c04600f002f87047'), spec)

    def test_length_mismatch_is_not_a_match(self):
        self.assertIsNone(match.first_difference(b'abc', b'abc'))
        self.assertEqual(match.first_difference(b'abc', b'abd'), 2)
        self.assertEqual(match.first_difference(b'abc', b'ab'), 2)
        self.assertEqual(match.first_difference(b'ab', b'abc'), 2)

    def test_function_extent_excludes_only_thumb_alignment(self):
        spec = match.ROUTINES['terrain']
        body = bytes(spec.size)
        self.assertEqual(match.extract_function_text(body + b'\xc0\x46', spec), body)
        for section in (body[:-2], body + b'\xc0\x46\xc0\x46', body + b'\x00\x00'):
            with self.subTest(length=len(section)), self.assertRaises(ValueError):
                match.extract_function_text(section, spec)

    def test_literal_pool_target_value_and_padding_are_independent(self):
        literal = match.Literal(0x1000, 0x1004, 0x02007F10, 'context')
        spec = match.Routine(match.ROOT / 'unused.c', 0x1000, 2, None, None,
                             'selected', None, literals=(literal,), symbol_size=8)
        section = bytes.fromhex('00480000107f0002')
        code = match.extract_function_text(section, spec)
        result = match.inspect_literals(code, section, spec)[0]
        self.assertTrue(result['candidate_pool_address_matches'])
        self.assertTrue(result['candidate_pool_value_matches'])
        changed_target = match.inspect_literals(bytes.fromhex('0148'), section, spec)[0]
        self.assertFalse(changed_target['candidate_pool_address_matches'])
        changed_value = match.inspect_literals(code, section[:-1] + b'\x03', spec)[0]
        self.assertFalse(changed_value['candidate_pool_value_matches'])
        changed_padding = section[:2] + b'\xc0\x46' + section[4:]
        self.assertFalse(match.literal_padding_matches(section, changed_padding, spec))
        for invalid in (section[:-1], section + b'\x00\x00', section[:2] + b'\xff\xff' + section[4:]):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                match.extract_function_text(invalid, spec)

    def test_literal_symbol_and_full_symbol_extent_are_required(self):
        literal = match.Literal(0x1000, 0x1004, 0x02007F10, 'context')
        spec = match.Routine(match.ROOT / 'unused.c', 0x1000, 2, None, None,
                             'selected', None, literals=(literal,), symbol_size=8)
        correct = '00001000 00000008 T selected\n02007f10 A context\n'
        match.require_symbols(correct, spec)
        for changed in (correct.replace('02007f10', '02007f14'),
                        correct.replace('00000008', '00000002'),
                        correct.replace('02007f10 A context\n', '')):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                match.require_symbols(changed, spec)

    def test_linked_symbol_addresses_and_extent_are_required(self):
        correct = ('0809d334 A ffta_eur_figure_height\n'
                   '0809d580 00000038 T ffta_eur_set_figure_grid_position\n')
        match.require_symbols(correct)
        for changed in (correct.replace('0809d334', '0809d336'),
                        correct.replace('0809d580', '0809d582'),
                        correct.replace('00000038', '00000036'),
                        correct.replace(' A ', ' U '),
                        correct.replace(' T ', ' D ')):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                match.require_symbols(changed)

    def test_selected_routine_uses_its_own_symbols_and_boundary(self):
        height = ('08135858 A ffta_eur_unit_position_value\n'
                  '0809d334 00000014 T ffta_eur_figure_height\n')
        match.require_symbols(height, match.ROUTINES['height'])
        with self.assertRaises(ValueError):
            match.require_symbols(height, match.ROUTINES['setter'])
        with self.assertRaises(ValueError):
            match.require_symbols(height.replace('08135858', '0813585a'),
                                  match.ROUTINES['height'])

    def test_every_declared_callee_must_have_the_selected_address(self):
        terrain = ('0801dd88 A ffta_eur_map_position_value\n'
                   '0801de78 A ffta_eur_map_position_flags\n'
                   '08135858 00000046 T ffta_eur_unit_position_value\n')
        match.require_symbols(terrain, match.ROUTINES['terrain'])
        for changed in (terrain.replace('0801dd88', '0801dd8a'),
                        terrain.replace('0801de78', '0801de7a'),
                        terrain.replace('0801de78 A ffta_eur_map_position_flags\n', '')):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                match.require_symbols(changed, match.ROUTINES['terrain'])

    def test_second_call_mismatch_is_detected_independently(self):
        spec = match.Routine(match.ROOT / 'unused.c', 0x1000, 8, 0x1000, 0x1008,
                             'selected', 'first', (match.Call(0x1004, 0x1004, 'second'),))
        good = bytes.fromhex('00f002f8fff7feff')
        self.assertTrue(all(call['candidate_helper_target_matches']
                            for call in match.inspect_calls(good, spec)))
        changed_second = bytes.fromhex('00f002f800f000f8')
        checks = match.inspect_calls(changed_second, spec)
        self.assertTrue(checks[0]['candidate_helper_target_matches'])
        self.assertFalse(checks[1]['candidate_helper_target_matches'])

    def test_repeated_helper_calls_are_checked_at_each_site(self):
        spec = match.Routine(match.ROOT / 'unused.c', 0x1000, 8, 0x1000, 0x1008,
                             'selected', 'shared', (match.Call(0x1004, 0x1008, 'shared'),))
        match.require_symbols('00001000 00000008 T selected\n00001008 A shared\n', spec)
        good = bytes.fromhex('00f002f800f000f8')
        self.assertTrue(all(call['candidate_helper_target_matches']
                            for call in match.inspect_calls(good, spec)))
        changed_second = bytes.fromhex('00f002f8fff7feff')
        checks = match.inspect_calls(changed_second, spec)
        self.assertTrue(checks[0]['candidate_helper_target_matches'])
        self.assertFalse(checks[1]['candidate_helper_target_matches'])


if __name__ == '__main__':
    unittest.main()
