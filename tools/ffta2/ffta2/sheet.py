"""FFTA2 unit sprite -> a new FFTA unit sprite, by a recipe (schema ffta2-recipe-1).

The result is a sheet and animations in the formats of `recomp assets export` (ffta-sprites-1,
ffta-animations-1): FFTA2's frames, recoloured into one of FFTA's unit palettes and placed as FFTA places its
units, and FFTA2's steps under FFTA's action numbers. Nothing of an FFTA sprite is used.
"""
from . import png

# FFTA's unit format, as Marche's sheet (0043) has it: 32x40 frames standing on (16, 40), at most 16 squares of
# 8x8 pixels per frame. Units stand with their feet ending on row 33 and are drawn 8 pixels lower (`at`).
FRAME_SIZE = (32, 40)
ORIGIN = (16, 40)
SQUARES = 16
FEET_ROW = 33
AT = [0, 8]
# The shadow FFTA draws into standing frames: (row, first x, last x) from the origin, the same on every unit sheet.
SHADOW = [(29, -7, 6), (30, -8, 7), (31, -8, 7), (32, -8, 7), (33, -7, 6), (34, -4, 3)]
SHADOW_ACTIONS = ['00', '32']   # standing, and standing with Defend: the only actions with a drawn shadow
BLACK = 1
PER_ROW = 16


class Sheet:
    """Frames of an indexed sheet, laid out in rows."""

    def __init__(self, width, height, pixels, palette, frame_size):
        self.width, self.height, self.pixels, self.palette = width, height, bytearray(pixels), palette
        self.fw, self.fh = frame_size
        self.per_row = width // self.fw

    def frame(self, n):
        x0, y0 = n % self.per_row * self.fw, n // self.per_row * self.fh
        return [self.pixels[(y0 + y) * self.width + x0:(y0 + y) * self.width + x0 + self.fw] for y in range(self.fh)]

    def put(self, n, rows):
        x0, y0 = n % self.per_row * self.fw, n // self.per_row * self.fh
        for y, row in enumerate(rows):
            self.pixels[(y0 + y) * self.width + x0:(y0 + y) * self.width + x0 + self.fw] = bytes(row)


def read_sheet(path, frame_size):
    width, height, pixels, palette = png.read(path.read_bytes())
    return Sheet(width, height, pixels, palette, frame_size)


def flat_colors(table):
    """{source index: target index} from the recipe's `colors`, which may be nested in named groups."""
    out = {}
    for key, value in table.items():
        if key.startswith('_'):
            continue
        if isinstance(value, dict):
            out.update(flat_colors(value))
        else:
            out[int(key)] = int(value)
    return out


def nearest(color, palette):
    return min(range(1, 16), key=lambda i: sum((a - b) ** 2 for a, b in zip(color, palette[i])))


def feet(rows, keep):
    """Row below the lowest pixel of the figure."""
    ys = [y for y, row in enumerate(rows) if any(keep(v) for v in row)]
    return ys[-1] + 1 if ys else len(rows)


def outline(rows, sources, to):
    """Pixels of the given indices at the edge of the drawing (next to transparency) become `to`."""
    h, w = len(rows), len(rows[0])
    out = [list(r) for r in rows]
    for y in range(h):
        for x in range(w):
            if rows[y][x] in sources and any(not (0 <= nx < w and 0 <= ny < h) or not rows[ny][nx]
                                             for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))):
                out[y][x] = to
    return out


def squares(rows):
    """Fewest 8x8 squares that cover the drawing, over every placing of the grid, as the build counts them."""
    points = [(x, y) for y, row in enumerate(rows) for x, v in enumerate(row) if v]
    return min(len({((x + ox) // 8, (y + oy) // 8) for x, y in points}) for ox in range(8) for oy in range(8))


def resolve(actions, action):
    """The action itself, or the one its same_as leads to."""
    seen = set()
    while action in actions and 'same_as' in actions[action] and action not in seen:
        seen.add(action)
        action = actions[action]['same_as']
    return actions.get(action)


def convert_unit(recipe, source, source_actions, colors):
    """A new FFTA sprite from an FFTA2 one.

    recipe: the `sprite` part of a recipe, with `first_index` and `origin` of the FFTA2 sheet added.
    source: Sheet of the FFTA2 sprite, its palette holding the FFTA2 colours at first_index + k.
    source_actions: `actions` of its ffta2-animations-1 file. colors: the 16 colours of the FFTA palette.
    Returns (sheet, actions, report).
    """
    first = recipe.get('first_index', 0)
    table = flat_colors(recipe.get('colors', {}))
    guessed = {}
    for v in sorted(set(source.pixels)):
        if v and v - first not in table:
            table[v - first] = guessed[v - first] = nearest(source.palette[v], colors)
    rule = recipe.get('outline')
    shadow_actions = set(recipe.get('shadow', SHADOW_ACTIONS))
    report = {'colors_guessed': {str(k): v for k, v in guessed.items()}, 'frames': [], 'dropped_steps': 0,
              'warnings': []}

    # Steps: FFTA2's, under FFTA's action numbers. A frame shown by a standing action gets the shadow, so the
    # same FFTA2 frame may become two FFTA frames.
    frames, actions = {}, {}
    for ours, theirs in recipe['actions'].items():
        if ours.startswith('_'):
            continue
        action = resolve(source_actions, theirs)
        if not action:
            report['warnings'].append('FFTA action %s: FFTA2 action %s not found' % (ours, theirs))
            continue
        shadow = ours in shadow_actions
        out = {}
        for view in ('front', 'back'):
            steps, current = [], None
            for step in action.get(view, []):
                if 'frame' not in step:
                    continue
                if step.get('op', 1) == 1:   # FFTA2: only op 1 shows a new frame, the others keep it
                    current = step['frame']
                if current is None:
                    continue
                time = step.get('time', 1)
                if time < 1:   # FFTA needs at least one sixtieth; FFTA2 has steps of none
                    report['dropped_steps'] += 1
                    continue
                key = (current, shadow)
                frames.setdefault(key, len(frames))
                while time > 0:
                    steps.append({'frame': frames[key], 'at': list(AT), 'time': min(time, 255)})
                    time -= 255
            if steps:
                out[view] = steps
        if out:
            actions[ours] = out

    # Frames: feet of the standing frame on FFTA's row, origin over origin.
    fw, fh = FRAME_SIZE
    standing = resolve(source_actions, recipe['actions'].get('00', '00')) or {}
    first_frame = next((s['frame'] for s in standing.get('front', []) if 'frame' in s and s.get('op', 1) == 1), 0)
    keep = lambda v: v and table.get(v - first) != BLACK   # noqa: E731
    dx = ORIGIN[0] - recipe['origin'][0]
    dy = FEET_ROW - feet(source.frame(first_frame), keep)
    rows_needed = (len(frames) + PER_ROW - 1) // PER_ROW
    result = Sheet(PER_ROW * fw, rows_needed * fh, bytes(PER_ROW * fw * rows_needed * fh), [], FRAME_SIZE)
    for (frame, shadow), n in frames.items():
        cell = [[table[v - first] if v else 0 for v in row] for row in source.frame(frame)]
        if rule:
            cell = outline(cell, set(rule['from']), rule['to'])
        out = [[0] * fw for _ in range(fh)]
        if shadow:
            for y, x0, x1 in SHADOW:
                for x in range(ORIGIN[0] + x0, ORIGIN[0] + x1 + 1):
                    out[y][x] = BLACK
        cut = 0
        for y, row in enumerate(cell):
            for x, v in enumerate(row):
                if v:
                    X, Y = x + dx, y + dy
                    if 0 <= X < fw and 0 <= Y < fh:
                        out[Y][X] = v
                    else:
                        cut += 1
        result.put(n, out)
        count = squares(out)
        report['frames'].append({'frame': n, 'source': frame, 'shadow': shadow, 'squares': count, 'cut': cut})
        if count > SQUARES:
            report['warnings'].append('frame %d (FFTA2 %d): %d squares of 8x8, FFTA allows %d' % (n, frame, count, SQUARES))
        if cut:
            report['warnings'].append('frame %d (FFTA2 %d): %d pixels outside the %dx%d frame' % (n, frame, cut, fw, fh))
    report['placed'] = [dx, dy]
    return result, actions, report
