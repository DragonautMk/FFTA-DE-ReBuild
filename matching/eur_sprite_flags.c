/* Independent candidate for EUR 0x08022F54. */
typedef unsigned short u16;
typedef unsigned int u32;

struct ffta_eur_sprite {
    u32 flags;
};

void ffta_eur_set_sprite_flags(struct ffta_eur_sprite *sprite, u16 clear_bits,
                                u16 set_bits)
{
    sprite->flags = (sprite->flags & ~clear_bits) | set_bits;
}
