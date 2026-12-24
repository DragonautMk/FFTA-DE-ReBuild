---
name: ffta-hd-upscale
description: Remaster FFTARecomp character portraits in the Ritz ink and watercolor style, align existing redraws to their game slots, or build 8x HD portrait mod ZIPs with an optional native version. Use for still portraits, including alternate outfits and colors. Sprite sheets and animations need a different workflow.
---

# FFTA HD portrait upscaling

Work from a local export for the requested region and the user's chosen artwork.
Keep the reference crops, generated masters, and previews in a private work
directory. Reuse an approved master when the request is to reproduce a result.
The fitting and packaging steps are deterministic for the same inputs and
toolchain. A fresh image generation can change the drawing.

## Select the portraits

Use Python 3.10+ and a JDK 17+ with the Java source launcher. The helper uses
only their standard libraries. From the project root, set `tool` to this skill's
`scripts/portraits.py` and `export_dir` to the existing editable export with
`data/portraits.json` and `graphics/portraits/`. If necessary, follow
`docs/modding.md` to run `recomp assets export <dataset> <new-folder>` from
the user's verified dataset. Keep exports out of version control.

```sh
tool=.cursor/skills/ffta-hd-upscale/scripts/portraits.py
export_dir=stage/hdwork/export
work=stage/ritz-redraw
python3 "$tool" prepare --export "$export_dir" --character Ritz --out "$work"
```

Choose new work and output paths. An exact case-insensitive name selects every
matching portrait. Inspect the printed users and check `data/characters.json`
when a character has several appearances or shares a portrait. For a specific
look, replace `--character Ritz` with `--slots 0058` or a list of four-digit IDs.
In the EUR example, 0058 is the red outfit, 0071 the winter jacket in the snowball
fight, and 0085 the white-haired appearance. Match by export, never by file order.

## Draw or reuse the art

1. Inspect each `ref-NNNN.png` with the image viewer. It is the visible native
   crop at 16x nearest neighbor. The helper restores the original margins later.
2. If the user already has a suitable transparent, tightly cropped redraw, copy it
   to `$work/art-NNNN.png`. Otherwise use the built-in ImageGen edit tool with
   transparent background and the [portrait prompts](references/portrait-prompts.md).
   Make one master first. For each related appearance, supply its own crop first
   and the approved master second to keep the same face and brushwork.
3. Inspect the generated cutout before copying it to `art-NNNN.png`. Its visible
   dimensions must each be at least eight times the printed crop size. Keep the
   accepted masters and exact prompts outside the mod for later reproductions.

For the original Ritz result on this workstation, look for the local masters
in `stage/ritz-portrait/` and verify their appearance against the new references.
When they match the request, reuse them directly.

```sh
for slot in 0058 0071 0085; do
  cp -n "stage/ritz-portrait/art-$slot.png" "$work/"
done
```

## Fit and package

```sh
output=stage/ritz-mod-v1
python3 "$tool" pack --work "$work" --out "$output" \
  --id ritz-portrait --name "Ritz Portraits" --version 1.0.0
```

Use a stable base ID and adapt the title. The helper checks the reference hashes,
keeps the facial features centered, fits the outer contour to the original rows
and checks coverage. It builds an unpacked mod and `<id>-hd.zip` with `mod.toml`
and 512×832 RGBA files under `hd/graphics/portraits/`. This targets mod API 3
and the exported base colors. Other display palettes may need separate matches.
See **HD pictures** in `docs/asset_pack.md` for `hd-template`.

Add `--native` for a separate 64×104 API 2 pack compatible with v1.4.0.
Use only one pack at a time. The native pack changes the colors that HD
matching depends on. Never distribute reference files or the entire work folder.

## Inspect and test

- View every `NNNN-check.png` from left to right — original, masked HD and
  optional native version. Look for clipped hair, a shifted gaze, broken trim,
  visible old pixels or a pinched silhouette. A misshapen face needs a better
  aligned master. A successful coverage count only checks that pixels exist.
- Check the target program's API with `recomp mods list`. Test each unpacked
  folder with `recomp assets check <dataset> <folder>`. For local project
  validation use `scripts/validation_unit.py` with isolated mod and save paths.
  If a matching scene is available, use `recomp runc <rom> --assets <folder>
  --state <snapshot> --frames <N> --out shot.ppm`. Inspect the portrait in
  `shot.hd.ppm` and check the reported picture count, scale and replaced pixels.
  The game can mirror the face. Keep source images in exported orientation.
- Deliver the requested PNGs or ZIP and a preview. State which appearances and
  program versions were tested. To install, extract the chosen ZIP in the mods
  directory, enable the mod under **System > Mods** and restart with mods.
