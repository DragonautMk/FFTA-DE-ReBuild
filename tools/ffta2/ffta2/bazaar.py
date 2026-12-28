"""FFTA2 bazaar: recipes (sysdata file 26) and the bazaar's groups of recipes (file 25).

A recipe is kept per equipment item (412 entries, 8 bytes): the loot needed to make it, up to three items of
items.json (431 to 634); making it puts the item on sale, it gives no item itself. Items without a recipe are
left out. A group (106 entries, 44 bytes) is one row of the bazaar list, named by strings/24 and described by
strings/53: the story point (`progress`) and save `flag` it needs, up to ten recipes with their `grade` (E to A,
the five marks of the row) and `order`, where the row is sorted in the list.

The layout follows itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): ShopRecipeGroupData and
ItemRecipeData; the names `progress` and `order` are those of items.json.
"""
import struct

from ffta2 import abilities

SYSDATA = abilities.SYSDATA
GROUP_FILE, RECIPE_FILE = 25, 26
GROUP_SIZE, RECIPE_SIZE = 44, 8
NAME_TABLE, DESCRIPTION_TABLE = 24, 53
SLOTS = 10
GRADES = ['none', 'E', 'D', 'C', 'B', 'A']


def _grade(value):
    return GRADES[value] if value < len(GRADES) else value


def read_recipes(data, names=()):
    """{item: recipe} of the items that have one."""
    out = {}
    for n in range(len(data) // RECIPE_SIZE):
        *ingredients, x06 = struct.unpack_from('<HHHH', data, n * RECIPE_SIZE)
        while ingredients and not ingredients[-1]:
            ingredients.pop()
        if ingredients or x06:
            out[n] = {'name': names[n] if n < len(names) else '', 'ingredients': ingredients}
            if x06:
                out[n]['x06'] = x06
    return out


def pack_recipes(recipes, count):
    out = bytearray(count * RECIPE_SIZE)
    for n, r in recipes.items():
        ingredients = list(r['ingredients']) + [0] * (3 - len(r['ingredients']))
        struct.pack_into('<HHHH', out, n * RECIPE_SIZE, *ingredients, r.get('x06', 0))
    return bytes(out)


def read_groups(data, names=(), item_names=()):
    out = {}
    for g in range(len(data) // GROUP_SIZE):
        progress, flag = struct.unpack_from('<HH', data, g * GROUP_SIZE)
        slots = [struct.unpack_from('<HBB', data, g * GROUP_SIZE + 4 + 4 * j) for j in range(SLOTS)]
        order = slots[-1][2]
        slots[-1] = slots[-1][:2] + (0,)
        recipes = []
        for item, grade, x03 in slots:
            r = {'item': item, 'grade': _grade(grade)}
            if item < len(item_names) and item:
                r['item_name'] = item_names[item]
            if x03:
                r['x03'] = x03
            recipes.append(r)
        while recipes and recipes[-1] == {'item': 0, 'grade': 'none'}:
            recipes.pop()
        out[g] = {'name': names[g] if g < len(names) else '', 'progress': progress, 'flag': flag, 'order': order,
                  'recipes': recipes}
    return out


def pack_groups(groups):
    out = b''
    for g in sorted(groups):
        group = groups[g]
        body = struct.pack('<HH', group['progress'], group['flag'])
        recipes = list(group['recipes']) + [{'item': 0, 'grade': 'none'}] * (SLOTS - len(group['recipes']))
        for j, r in enumerate(recipes):
            grade = GRADES.index(r['grade']) if isinstance(r['grade'], str) else r['grade']
            body += struct.pack('<HBB', r['item'], grade, group['order'] if j == SLOTS - 1 else r.get('x03', 0))
        out += body
    return out
