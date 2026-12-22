/* Independent candidate for EUR 0x08022FD4. */
typedef unsigned char u8;

struct ffta_eur_sprite {
    u8 unknown_00_1c[0x1d];
    u8 palette;
};

void ffta_eur_set_sprite_palette(struct ffta_eur_sprite *sprite, u8 palette)
{
    sprite->palette = palette;
}
