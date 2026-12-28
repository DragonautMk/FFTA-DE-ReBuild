"""FFTA2 unit sprite -> FFTA sprite sheet, by a recipe (schema ffta2-recipe-1).

The FFTA sheet keeps its layout and animations; each of its frames is drawn again from an FFTA2 frame, with the
feet where the FFTA frame has them. Colours go from the FFTA2 palette to the 15 of the FFTA sheet by the recipe's
table, the rest by the nearest colour.
"""
from . import png

MARK = (0x60, 0x00, 0x60)   # dark purple: places that the original frame does not use
SHADOW_ROWS = range(29, 35)  # rows of the drawn shadow in a 40-pixel-high FFTA frame
BLACK = 1
BLACK_RUN = bytes([BLACK] * 10)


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

    def count(self):
        return self.per_row * (self.height // self.fh)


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


def anchor(rows, keep, last=6):
    """Feet of a figure: x = mean of the kept pixels in its lowest `last` rows, y = one below the lowest kept row."""
    ys = [y for y, row in enumerate(rows) if any(keep(v) for v in row)]
    if not ys:
        return len(rows[0]) // 2, len(rows)
    bottom = ys[-1]
    xs = [x for y in range(max(0, bottom - last + 1), bottom + 1) for x, v in enumerate(rows[y]) if keep(v)]
    return round(sum(xs) / len(xs)), bottom + 1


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


def turn(rows, degrees):
    """Rows turned counter-clockwise by 90, 180 or 270 degrees."""
    for _ in range(degrees // 90 % 4):
        w = len(rows[0])
        rows = [[rows[y][w - 1 - x] for y in range(len(rows))] for x in range(w)]
    return rows


def bbox(rows):
    xs = [x for row in rows for x, v in enumerate(row) if v]
    ys = [y for y, row in enumerate(rows) if any(row)]
    return (min(xs), min(ys), max(xs) + 1, max(ys) + 1) if xs else None


def convert_sprite(recipe, source, target, target_colors):
    """Draw the frames of `target` (a Sheet of the FFTA sprite) again from `source` (a Sheet of the FFTA2 sprite).

    recipe: the `sprite` part of a recipe. source.palette holds the FFTA2 colours, the pixels the indices
    first_index + k. target_colors: the 16 colours of the FFTA palette that the colours are matched to.
    Returns (sheet, report).
    """
    first = recipe.get('first_index', 0)
    colors = flat_colors(recipe.get('colors', {}))
    used, guessed = set(), {}
    for v in set(source.pixels):
        if v:
            k = v - first
            used.add(k)
            if k not in colors:
                colors[k] = guessed[k] = nearest(source.palette[v], target_colors)
    rule = recipe.get('outline')
    mark = next((i for i, c in enumerate(target.palette) if tuple(c) == MARK), None)
    shadow_frame = target.frame(recipe.get('shadow_frame', 0))
    shadow = {y: [x for x, v in enumerate(shadow_frame[y]) if v == BLACK] for y in SHADOW_ROWS}
    shadow = {y: (min(xs), max(xs)) for y, xs in shadow.items() if xs}
    fw, fh = target.fw, target.fh
    columns = recipe.get('columns')
    result = Sheet(target.width, target.height, bytes(len(target.pixels)), target.palette, (fw, fh))
    report = {'colors_guessed': {str(k): v for k, v in sorted(guessed.items())}, 'frames': {}, 'warnings': []}
    frames = recipe['frames']

    def has_shadow(rows):   # a run of 10 black pixels in the shadow rows
        return any(BLACK_RUN in bytes(rows[y]) for y in SHADOW_ROWS)

    for key in sorted(frames, key=int):
        n, pose = int(key), frames[key]
        pose = {'frame': pose} if isinstance(pose, int) else pose
        original = target.frame(n)
        if pose.get('original'):
            result.put(n, original)
            report['frames'][key] = {'original': True}
            continue
        if 'same_as' in pose:
            result.put(n, result.frame(int(pose['same_as'])))
            report['frames'][key] = {'same_as': int(pose['same_as'])}
            continue
        tx, ty = anchor(original, lambda v: v not in (0, BLACK, mark))
        out = [[0] * fw for _ in range(fh)]
        if pose.get('shadow', has_shadow(original)):
            for y, (x0, x1) in shadow.items():
                for x in range(x0, x1 + 1):
                    out[y][x] = BLACK
        cell = [[colors[v - first] if v else 0 for v in row] for row in source.frame(pose['frame'])]
        if rule:
            cell = outline(cell, set(rule['from']), rule['to'])
        if pose.get('flip'):
            cell = [row[::-1] for row in cell]
        if pose.get('rotate'):
            cell = turn(cell, pose['rotate'])
        sx, sy = anchor(cell, lambda v: v not in (0, BLACK))
        dx, dy = tx - sx + pose.get('dx', 0), ty - sy + pose.get('dy', 0)
        bx0, by0, bx1, by1 = bbox(cell) or (0, 0, 0, 0)
        if 'dx' not in pose:   # keep the drawing inside the frame, moving it sideways as little as possible
            if bx1 + dx > fw:
                dx -= bx1 + dx - fw
            if bx0 + dx < 0:
                dx -= bx0 + dx
        drawn = [x for x in range(fw) if any(out[y][x] for y in range(fh))]   # the shadow, if any

        def span(d):   # 8-pixel columns covered by the drawing and the shadow when moved by d
            xs = drawn + [bx0 + d, bx1 - 1 + d]
            return max(xs) // 8 - min(xs) // 8 + 1
        if columns and bx1 > bx0 and span(dx) > columns:
            # the game cuts a frame into 8x8 squares; a drawing that spills into one more column needs wider
            # pieces, which vanish at the edge of the screen
            if 'dx' in pose:
                report['warnings'].append('frame %d: covers %d columns of 8 pixels with its dx' % (n, span(dx)))
            else:
                for d in (1, -1, 2, -2, 3, -3):
                    if span(dx + d) <= columns and bx0 + dx + d >= 0 and bx1 + dx + d <= fw:
                        dx += d
                        break
                else:
                    report['warnings'].append('frame %d: covers %d columns of 8 pixels' % (n, span(dx)))
        lost = 0
        for y, row in enumerate(cell):
            for x, v in enumerate(row):
                if v:
                    X, Y = x + dx, y + dy
                    if 0 <= X < fw and 0 <= Y < fh:
                        out[Y][X] = v
                    else:
                        lost += 1
        if mark is not None:
            for y in range(fh):
                for x in range(fw):
                    if not out[y][x] and original[y][x] == mark:
                        out[y][x] = mark
        result.put(n, out)
        shift = dx - (tx - sx)
        report['frames'][key] = {'frame': pose['frame'], 'feet': [tx, ty], 'moved': shift, 'cut': lost}
        if lost:
            report['warnings'].append('frame %d: %d pixels cut off at the edge of the frame' % (n, lost))
    missing = [n for n in range(target.count()) if str(n) not in frames and any(any(r) for r in target.frame(n))]
    if missing:
        report['warnings'].append('frames without a source, left empty: %s' % missing)
    report['colors_used'] = sorted(used)
    return result, report


def read_sheet(path, frame_size):
    width, height, pixels, palette = png.read(path.read_bytes())
    return Sheet(width, height, pixels, palette, frame_size)
