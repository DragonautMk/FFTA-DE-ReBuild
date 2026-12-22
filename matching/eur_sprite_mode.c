/* Independent candidate for EUR 0x08022F98. */
typedef unsigned char u8;
typedef unsigned short u16;

struct ffta_eur_sprite_animation {
    u8 unknown[20];
};

struct ffta_eur_sprite {
    u8 unknown_00_09[10];
    u16 frame;
    u16 animation_mode;
    u8 unknown_0e_33[0x26];
    struct ffta_eur_sprite_animation *animations;
    struct ffta_eur_sprite_animation *current_animation;
};

void ffta_eur_set_sprite_mode(struct ffta_eur_sprite *sprite, int mode)
{
    sprite->animation_mode = mode;
    sprite->frame = 0;
    sprite->current_animation = sprite->animations + mode;
}
