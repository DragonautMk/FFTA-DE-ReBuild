import java.awt.image.BufferedImage;
import java.io.IOException;
import java.nio.file.Path;
import java.util.Arrays;
import javax.imageio.ImageIO;
import static java.awt.image.BufferedImage.*;
import static java.lang.Math.*;

/** Convert a tightly cropped, transparent illustration to the game's portrait layout. */
class Portraits {
    static final int W = 64, H = 104, SCALE = 8;

    // Right and bottom are exclusive. Ignore faint alpha at the edge of a generated cutout.
    record Outline(double[] left, double[] right, int x, int y, int width, int height) {
        static Outline measure(BufferedImage image, int threshold) throws IOException {
            int w = image.getWidth(), h = image.getHeight();
            int x0 = w, y0 = h, x1 = 0, y1 = 0;
            double[] left = new double[h], right = new double[h];
            for (int y = 0; y < h; y++) {
                int start = 0, end = w;
                while (start < end && image.getRGB(start, y) >>> 24 < threshold) start++;
                while (end > start && image.getRGB(end - 1, y) >>> 24 < threshold) end--;
                left[y] = start;
                right[y] = start == end ? 0 : end;
                if (start == end) continue;
                x0 = min(x0, start);
                x1 = max(x1, end);
                y0 = min(y0, y);
                y1 = y + 1;
            }
            if (y1 == 0) throw new IOException("Empty portrait or insufficient alpha.");
            return new Outline(left, right, x0, y0, x1 - x0, y1 - y0);
        }

        BufferedImage reference(BufferedImage original) {
            var out = new BufferedImage(width * 16, height * 16, TYPE_INT_ARGB);
            for (int j = 0; j < out.getHeight(); j++)
                for (int i = 0; i < out.getWidth(); i++)
                    out.setRGB(i, j, original.getRGB(x + i / 16, y + j / 16));
            return out;
        }
    }

    static BufferedImage read(Path file) throws IOException {
        var image = ImageIO.read(file.toFile());
        if (image == null || !image.getColorModel().hasAlpha())
            throw new IOException("Expected a transparent image in " + file);
        return image;
    }

    static BufferedImage cutout(Path file, Outline target) throws IOException {
        var raw = read(file);
        var bounds = Outline.measure(raw, 195);
        int w = raw.getWidth(), h = raw.getHeight();
        if (bounds.width < target.width * SCALE || bounds.height < target.height * SCALE)
            throw new IOException("Redraw too small for 8x. Supply a high-resolution cutout.");
        boolean transparent = false;
        for (int y = 0; !transparent && y < h; y++)
            for (int x = 0; x < w; x++)
                if (raw.getRGB(x, y) >>> 24 < 32) { transparent = true; break; }
        if (!transparent) throw new IOException("Missing transparent background in " + file);
        // Keep fine antialiasing on tight crops. Remove larger, accidental exterior padding.
        if (w - bounds.width > w / 100 || h - bounds.height > h / 100)
            return raw.getSubimage(bounds.x, bounds.y, bounds.width, bounds.height);
        return raw;
    }

    static double smooth(double[] edge, double y, double sigma, int first, int end) {
        double total = 0, weights = 0;
        for (int i = max(first, (int)(y - 3.5 * sigma)); i < min(end, (int)(y + 3.5 * sigma) + 1); i++) {
            double weight = exp(-0.5 * pow((y - i - 0.5) / sigma, 2));
            total += weight * edge[i];
            weights += weight;
        }
        return total / weights;
    }

    static int channel(double value) {
        return (int)round(max(0, min(255, value)));
    }

    static int rgb(double r, double g, double b) {
        return 0xff000000 | channel(r) << 16 | channel(g) << 8 | channel(b);
    }

    // Fill small internal gaps from the nearest ink on the same scanline. A transparent
    // texel inside the game's silhouette would let the low-resolution face show through.
    static int nearestInk(BufferedImage art, int x, int y) {
        int pixel = art.getRGB(x, y);
        if (pixel >>> 24 >= 180) return pixel;
        for (int d = 1; d < art.getWidth(); d++) {
            if (x + d < art.getWidth() && art.getRGB(x + d, y) >>> 24 >= 180) return art.getRGB(x + d, y);
            if (x >= d && art.getRGB(x - d, y) >>> 24 >= 180) return art.getRGB(x - d, y);
        }
        return 0;
    }

    static int sample(BufferedImage art, Outline outline, double x, double y, double dx, double dy) {
        double red = 0, green = 0, blue = 0, weight = 0;
        // Sixteen sub-samples per output pixel, weighted by the source alpha.
        for (int j = 0; j < 4; j++) {
            int row = max(0, min(art.getHeight() - 1, (int)(y + (j - 1.5) * dy / 32)));
            if (outline.right[row] <= outline.left[row]) continue;
            for (int i = 0; i < 4; i++) {
                double col = x + (i - 1.5) * dx / 32;
                int ix = (int)max(outline.left[row], min(outline.right[row] - 1, col));
                int c = nearestInk(art, ix, row);
                double a = (c >>> 24) / 255.0;
                red += a * (c >> 16 & 255);
                green += a * (c >> 8 & 255);
                blue += a * (c & 255);
                weight += a;
            }
        }
        return weight == 0 ? 0 : rgb(red / weight, green / weight, blue / weight);
    }

    static BufferedImage fit(BufferedImage original, Outline target, BufferedImage art) throws IOException {
        var source = Outline.measure(art, 195);
        var hd = new BufferedImage(W * SCALE, H * SCALE, TYPE_INT_ARGB);
        double dy = art.getHeight() / (double)target.height;
        int covered = 0, bottom = target.y + target.height;
        for (int row = target.y * SCALE; row < bottom * SCALE; row++) {
            double y = (row + .5) / SCALE, sy = (y - target.y) * dy;
            double sigma = min(1.55, .25 + (y - target.y) * .14);
            double left = smooth(target.left, y, sigma, target.y, bottom) - .45;
            double right = smooth(target.right, y, sigma, target.y, bottom) + .45;
            double a = smooth(source.left, sy, sigma * dy * .52, 0, art.getHeight());
            double b = smooth(source.right, sy, sigma * dy * .52, 0, art.getHeight());
            double crown = max(0, 1 - (y - target.y) / (target.height * .34));
            for (int col = 0; col < W * SCALE; col++) {
                double x = (col + .5) / SCALE;
                boolean drawn = original.getRGB(col / SCALE, row / SCALE) >>> 24 > 0;
                if (!drawn && (x < left || x >= right)) continue;
                // Keep the face in the original coordinate system. Blend toward a scanline
                // fit near the temples and crown, where a simple resize can leave holes.
                double u = (x - left) / (right - left);
                double center = (x - target.x) / target.width * art.getWidth();
                double adjustment = (a + u * (b - a)) - center;
                double edge = pow(min(1, abs((u - .5) * 2)), 3.3);
                double sx = center + adjustment * (crown + (1 - crown) * edge);
                int color = sample(art, source, sx, sy, (b - a) / (right - left), dy);
                if (drawn && color == 0)
                    throw new IOException("Uncovered portrait at " + col + "," + row + ". Check the cutout.");
                if (drawn) covered++;
                hd.setRGB(col, row, color);
            }
        }
        System.out.printf("Covered %d visible pixels at 8x.%n", covered);
        return hd;
    }

    static double[] triple(int color) {
        return new double[]{color >> 16 & 255, color >> 8 & 255, color & 255};
    }

    static double distance(double[] a, double[] b) {
        double r = a[0] - b[0], g = a[1] - b[1], blue = a[2] - b[2];
        return r * r + g * g * 1.35 + blue * blue * .9;
    }

    // Seed with the most distant colors so small details such as eyes survive.
    static BufferedImage palette(int[] pixels, int count) {
        double[][] centers = new double[count][3];
        double[][] colors = Arrays.stream(pixels).mapToObj(Portraits::triple).toArray(double[][]::new);
        double[] error = new double[pixels.length];
        Arrays.fill(error, Double.MAX_VALUE);
        int worst = 0;
        while (pixels[worst] == 0) worst++;
        for (int k = 0; k < count; k++) {
            centers[k] = colors[worst].clone();
            double largest = -1;
            for (int i = 0; i < pixels.length; i++) {
                if (pixels[i] == 0) continue;
                error[i] = min(error[i], distance(colors[i], centers[k]));
                if (error[i] > largest) { largest = error[i]; worst = i; }
            }
        }
        int[] index = new int[pixels.length];
        for (int pass = 0; pass < 32; pass++) {
            int[] n = new int[count];
            double[][] total = new double[count][3];
            boolean changed = false;
            for (int i = 0; i < pixels.length; i++) {
                if (pixels[i] == 0) continue;
                double best = Double.MAX_VALUE;
                int nearest = 0;
                for (int k = 0; k < count; k++) {
                    double d = distance(colors[i], centers[k]);
                    if (d < best) { best = d; nearest = k; }
                }
                changed |= index[i] != nearest;
                index[i] = nearest;
                n[nearest]++;
                for (int t = 0; t < 3; t++) total[nearest][t] += colors[i][t];
            }
            if (!changed) break;
            for (int k = 0; k < count; k++)
                if (n[k] > 0) for (int t = 0; t < 3; t++) centers[k][t] = total[k][t] / n[k];
        }
        var image = new BufferedImage(W, H, TYPE_INT_ARGB);
        for (int i = 0; i < pixels.length; i++) {
            if (pixels[i] == 0) continue;
            double[] v = centers[index[i]];
            image.setRGB(i % W, i / W, rgb(v[0], v[1], v[2]));
        }
        return image;
    }

    static BufferedImage fallback(BufferedImage original, BufferedImage hd) {
        int[] down = new int[W * H];
        for (int p = 0; p < down.length; p++) {
            int x = p % W, y = p / W;
            if (original.getRGB(x, y) >>> 24 == 0) continue;
            double r = 0, g = 0, b = 0, sum = 0;
            for (int j = 0; j < SCALE; j++) for (int i = 0; i < SCALE; i++) {
                double wt = .1 + 3 * exp(-((i - 3.5) * (i - 3.5) + (j - 3.5) * (j - 3.5)) / 6);
                int c = hd.getRGB(x * SCALE + i, y * SCALE + j);
                r += (c >> 16 & 255) * wt;
                g += (c >> 8 & 255) * wt;
                b += (c & 255) * wt;
                sum += wt;
            }
            down[p] = rgb(r / sum, g / sum, b / sum);
        }
        int[] sharp = down.clone();
        for (int p = 0; p < down.length; p++) {
            if (down[p] == 0) continue;
            double[] v = triple(down[p]), mean = new double[3];
            int count = 0;
            for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
                int a = p + i + j * W;
                if (a < 0 || a >= down.length || down[a] == 0 || abs(a % W - p % W) > 1) continue;
                double[] c = triple(down[a]);
                count++;
                for (int t = 0; t < 3; t++) mean[t] += c[t];
            }
            for (int t = 0; t < 3; t++) v[t] += .64 * (v[t] - mean[t] / count);
            sharp[p] = rgb(v[0], v[1], v[2]);
        }
        return palette(sharp, 46);
    }

    static BufferedImage preview(BufferedImage original, BufferedImage hd, BufferedImage small, int top) {
        int width = W * SCALE, start = min(40, top) * SCALE;
        var view = new BufferedImage(width * (small == null ? 2 : 3), H * SCALE - start, TYPE_INT_RGB);
        for (int y = start; y < H * SCALE; y++) for (int x = 0; x < width; x++) {
            int i = x / SCALE, j = y / SCALE, color = original.getRGB(i, j);
            boolean visible = color >>> 24 > 0;
            int bg = 0x394455;
            view.setRGB(x, y - start, visible ? color : bg);
            view.setRGB(width + x, y - start, visible ? hd.getRGB(x, y) : bg);
            if (small != null) view.setRGB(2 * width + x, y - start, visible ? small.getRGB(i, j) : bg);
        }
        return view;
    }

    static void save(BufferedImage image, Path path) throws IOException {
        if (!ImageIO.write(image, "png", path.toFile())) throw new IOException("No PNG writer.");
    }

    public static void main(String[] args) throws IOException {
        ImageIO.setUseCache(false);
        String mode = args[0];
        Path originals = Path.of(args[1]), art = Path.of(args[2]), out = Path.of(args[3]);
        for (int i = 4; i < args.length; i++) {
            String id = args[i];
            System.out.print(id + "  ");
            var original = read(originals.resolve(id + ".png"));
            if (original.getWidth() != W || original.getHeight() != H)
                throw new IOException(id + " needs a 64x104 native reference.");
            var target = Outline.measure(original, 128);
            if (mode.equals("prepare")) {
                save(target.reference(original), out.resolve("ref-" + id + ".png"));
                System.out.printf("Crop %dx%d at (%d,%d)%n", target.width, target.height, target.x, target.y);
                continue;
            }
            var input = cutout(art.resolve("art-" + id + ".png"), target);
            var hd = fit(original, target, input);
            save(hd, out.resolve(id + "-hd.png"));
            var small = mode.equals("both") ? fallback(original, hd) : null;
            if (small != null) save(small, out.resolve(id + "-native.png"));
            save(preview(original, hd, small, target.y), out.resolve(id + "-check.png"));
        }
    }
}
