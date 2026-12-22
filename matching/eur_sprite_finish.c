/* Independent candidate for EUR 0x08022FD8. */
typedef unsigned int u32;

struct ffta_eur_sprite {
    u32 flags;
};

void ffta_eur_finish_sprite(void *raw_sprite)
{
    struct ffta_eur_sprite *sprite = raw_sprite;

    sprite->flags = (sprite->flags & 0xfffdff7f) | 0x00090000;
}
