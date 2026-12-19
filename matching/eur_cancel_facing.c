/* Independent, not-yet-matched EUR candidate for 0x0809BA84. */
typedef unsigned char u8;
typedef signed char s8;
typedef unsigned short u16;
typedef unsigned int u32;

struct ffta_unit {
    u8 unknown_00_03[4];
    u8 appearance;
};

struct ffta_figure {
    struct ffta_unit *unit;
    u8 unknown_04_1d[0x1a];
    u8 palette;
    u8 facing;
    u8 unknown_20_2f[0x10];
    u32 flags;
    u16 animation_id;
    u16 requested_animation;
    u8 unknown_38_3f[8];
    void *manager;
    void *sprite;
    void *effect;
    void *extra_sprites[2];
};

extern void ffta_eur_reset_figure(struct ffta_figure *figure);
extern void ffta_eur_remove_sprite(void *manager, void *sprite);
extern void ffta_eur_apply_figure_animation(struct ffta_figure *figure, u16 animation,
                                            s8 facing, int use_flags);
extern void ffta_eur_set_sprite_flags(void *sprite, u16 value, u16 mask);
extern void ffta_eur_set_sprite_mode(void *sprite, u16 mode);
extern void ffta_eur_finish_sprite(void *sprite);
extern int ffta_eur_item_property(u16 item, u16 property);
extern void *ffta_eur_create_sprite(void *manager, void *sprite, int mode, u16 frame,
                                     u16 id, int animation, int layer);
extern void ffta_eur_set_sprite_palette(void *sprite, u8 palette);
extern void ffta_eur_effect_enable(void *effect, u16 enabled);
extern const u8 ffta_eur_extra_sprite_frames[];
extern const u8 ffta_eur_extra_sprite_other_frames[];

#define CLEAR_EXTRA_SPRITES()                                             \
    for (sprite = figure->extra_sprites, i = 1; i >= 0; sprite++, i--) { \
        if (*sprite) {                                                    \
            ffta_eur_remove_sprite(figure->manager, *sprite);             \
            *sprite = 0;                                                  \
        }                                                                 \
    }

#define SET_EXTRA_FLAGS(value, mask)                                     \
    for (sprite = figure->extra_sprites, i = 1; i >= 0; sprite++, i--) { \
        if (*sprite)                                                      \
            ffta_eur_set_sprite_flags(*sprite, value, mask);              \
    }

void ffta_eur_set_figure_facing_mode(struct ffta_figure *figure, u16 mode,
                                     s8 facing, u16 item)
{
    void **sprite;
    int i;
    int category;
    int animation = 0;
    int sprite_id = 0;
    int sprite_animation = 0;
    int palette = 0;

    if (facing < 0)
        facing = figure->facing;

    switch (mode) {
    case 10:
        ffta_eur_reset_figure(figure);
        /* fall through */
    case 0:
    case 9:
        CLEAR_EXTRA_SPRITES();
        ffta_eur_apply_figure_animation(figure, 0, facing, 1);
        ffta_eur_set_sprite_flags(figure->sprite, 0x100, 2);
        SET_EXTRA_FLAGS(0x100, 2);
        if ((figure->flags & 0xc0) || mode == 9) {
            if (figure->requested_animation == 0)
                ffta_eur_set_sprite_mode(figure->sprite, 1);
            ffta_eur_set_sprite_flags(figure->sprite, 0, 0x100);
            SET_EXTRA_FLAGS(0, 0x100);
        }
        break;
    case 11:
        CLEAR_EXTRA_SPRITES();
        switch (figure->unit->appearance) {
        case 29:
        case 32:
        case 72:
        case 73:
            animation = 4;
            break;
        default:
            animation = 0;
        }
        ffta_eur_apply_figure_animation(figure, animation, facing, 0);
        ffta_eur_set_sprite_flags(figure->sprite, 0, 0x102);
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    case 1:
        CLEAR_EXTRA_SPRITES();
        ffta_eur_apply_figure_animation(figure, 4, facing, 1);
        ffta_eur_set_sprite_flags(figure->sprite, 0, 0x102);
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    case 2:
        CLEAR_EXTRA_SPRITES();
        ffta_eur_apply_figure_animation(figure, 64, facing, 1);
        ffta_eur_set_sprite_flags(figure->sprite, 0, 0x102);
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    case 4:
        CLEAR_EXTRA_SPRITES();
        ffta_eur_apply_figure_animation(figure, 68, facing, 1);
        break;
    case 3:
        CLEAR_EXTRA_SPRITES();
        ffta_eur_apply_figure_animation(figure, 72, facing, 1);
        break;
    case 5:
        CLEAR_EXTRA_SPRITES();
        if (figure->flags & 0x40) {
            ffta_eur_apply_figure_animation(figure, 8, facing, 1);
            ffta_eur_set_sprite_flags(figure->sprite, 0, 0x8000);
            SET_EXTRA_FLAGS(0, 0x8000);
            ffta_eur_finish_sprite(figure->sprite);
        } else {
            ffta_eur_apply_figure_animation(figure, 8, facing, 1);
        }
        break;
    default:
        if (item == 0) {
            category = -1;
        } else {
            category = ffta_eur_item_property(item, 3);
            sprite_id = ffta_eur_item_property(item, 9);
            palette = ffta_eur_item_property(item, 8);
        }
        switch (category) {
        case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 9:
            category = 1;
            break;
        case 8: case 15:
            category = 2;
            break;
        case 13: case 14:
            category = 3;
            break;
        case 19:
            category = 4;
            break;
        case 10: case 11: case 12: case 16:
            category = 5;
            break;
        case 18:
            category = 6;
            break;
        case 17:
            category = 7;
            break;
        default:
            category = 0;
        }
        switch (mode) {
        case 6:
            sprite_animation = 0;
            switch (category) {
            case 1: animation = 80; break;
            case 2: animation = 92; break;
            case 3: animation = 104; break;
            case 4: animation = 112; break;
            case 5: animation = 116; break;
            default: animation = 48; break;
            }
            break;
        case 7:
            sprite_animation = 4;
            switch (category) {
            case 1: animation = 84; break;
            case 2: animation = 96; break;
            case 3: animation = 108; break;
            case 4: animation = 112; break;
            case 5: animation = 120; break;
            default: animation = 52; break;
            }
            break;
        case 8:
            sprite_animation = 8;
            switch (category) {
            case 1: animation = 88; break;
            case 2: animation = 100; break;
            case 3: animation = 112; break;
            case 4: animation = 112; break;
            case 5: animation = 124; break;
            default: animation = 56; break;
            }
            break;
        case 12:
            animation = 48;
            sprite_id = 185;
            sprite_animation = 0;
            category = 1;
            palette = 2;
            break;
        case 13:
            animation = 48;
            sprite_id = 185;
            sprite_animation = 4;
            category = 1;
            palette = 1;
            break;
        case 14:
        case 15:
            animation = 28;
            category = 0;
            break;
        case 16:
            animation = 148;
            goto special_sprite;
        case 17:
            animation = 152;
        special_sprite:
            category = 1;
            sprite_animation = 16;
            sprite_id = 126;
            if (item == 45)
                sprite_id = 124;
            break;
        }
        ffta_eur_apply_figure_animation(figure, animation, facing, 1);
        if (category == 0) {
            for (sprite = figure->extra_sprites, i = 1; i < 3; sprite++, i++) {
                void *created = ffta_eur_create_sprite(figure->manager, *sprite, 1,
                    ffta_eur_extra_sprite_other_frames[i - 1], figure->animation_id,
                    animation + facing, i);
                if (created != (void *)-1) {
                    *sprite = created;
                    palette = figure->palette;
                    if (mode == 13)
                        palette = 1;
                    if (mode == 12)
                        palette = 2;
                    ffta_eur_set_sprite_palette(created, palette);
                }
            }
        } else {
            int count = 2;
            if (figure->flags & 2)
                count = 1;
            for (i = 0; i < count; i++) {
                void *created = ffta_eur_create_sprite(figure->manager, figure->extra_sprites[i], 1,
                    ffta_eur_extra_sprite_frames[i], sprite_id, sprite_animation + facing, i);
                if (created != (void *)-1) {
                    figure->extra_sprites[i] = created;
                    if (i > 0)
                        palette = 6;
                    if ((u16)(mode - 12) <= 1)
                        ffta_eur_effect_enable(created, 1);
                    ffta_eur_set_sprite_palette(figure->extra_sprites[i], palette);
                }
            }
        }
        break;
    }
}
