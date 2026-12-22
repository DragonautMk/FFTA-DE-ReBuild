/* Independent, byte-matched EUR candidate for 0x0809BA84. */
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
extern void ffta_eur_apply_figure_animation(struct ffta_figure *figure, int animation,
                                            int facing, int use_flags);
extern void ffta_eur_set_sprite_flags(void *sprite, u16 clear_bits, u16 set_bits);
extern void ffta_eur_set_sprite_mode(void *sprite, int mode);
extern void ffta_eur_finish_sprite(void *sprite);
extern int ffta_eur_item_property(u16 item, u16 property);
extern void *ffta_eur_create_sprite(void *manager, void *sprite, int mode, u16 frame,
                                     int id, int animation, int layer);
extern void ffta_eur_set_sprite_palette(void *sprite, u8 palette);
extern void ffta_eur_effect_enable(void *effect, u16 enabled);
extern const u8 ffta_eur_extra_sprite_frames[];
extern const u8 ffta_eur_extra_sprite_other_frames[];

#define CLEAR_SIMPLE()                                                           \
    for (work.sprite = figure->extra_sprites, i = 1; i >= 0; work.sprite++, i--) { \
        if (*work.sprite) {                                                     \
            ffta_eur_remove_sprite(figure->manager, *work.sprite);              \
            *work.sprite = 0;                                                   \
        }                                                                       \
    }

#define CLEAR_EXTRA_SPRITES()                                                   \
    extra = figure->extra_sprites;                                              \
    for (i = 1, work.sprite = extra; i >= 0; work.sprite++, i--) {              \
        if (*work.sprite) {                                                     \
            ffta_eur_remove_sprite(figure->manager, *work.sprite);              \
            *work.sprite = 0;                                                   \
        }                                                                       \
    }

#define SET_EXTRA_FLAGS(clear_bits, set_bits)                                   \
    for (work.sprite = extra, i = 1; i >= 0; work.sprite++, i--) {              \
        if (*work.sprite)                                                       \
            ffta_eur_set_sprite_flags(*work.sprite, clear_bits, set_bits);      \
    }

void ffta_eur_set_figure_facing_mode(struct ffta_figure *figure, u16 mode,
                                     s8 facing, u16 item)
{
    /* These uses do not overlap; sharing them affects the matching build. */
    union { void **sprite; int animation; } work;
    int palette;
    int sprite_id;
    int sprite_animation;
    int i;

    if (facing < 0)
        facing = figure->facing;

    palette = 0;
    sprite_id = 0;
    sprite_animation = 0;
    work.animation = 0;

    switch (mode) {
    case 10:
        ffta_eur_reset_figure(figure);
        /* fall through */
    case 0:
    case 9: {
        register void **extra;
        register void **cursor;
        /* Share zero as a flag value and null pointer in the pinned ARM build. */
        register u32 zero;
        /* Keep the shift live for the pinned compiler; no instruction is emitted. */
        register u32 shifted_facing = (u32)(u8)facing << 24;
        __asm__ volatile("" : : "r"(shifted_facing));
        extra = figure->extra_sprites;
        cursor = extra;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        ffta_eur_apply_figure_animation(figure, 0, (int)shifted_facing >> 24, 1);
        ffta_eur_set_sprite_flags(figure->sprite, 0x100, 2);
        SET_EXTRA_FLAGS(0x100, 2);
        if ((figure->flags & 0xc0) || mode == 9) {
            if (figure->requested_animation == 0)
                ffta_eur_set_sprite_mode(figure->sprite, 1);
            ffta_eur_set_sprite_flags(figure->sprite, zero, 0x100);
            SET_EXTRA_FLAGS(0, 0x100);
        }
        break;
    }
    case 11: {
        register void **extra;
        register void **cursor;
        register u32 zero;
        int local_animation;
        register u32 raw_facing = (u8)facing;
        register u32 shifted_facing;
        /* Keep these temporaries live for the pinned compiler; emit no instructions. */
        __asm__ volatile("" : "+r"(raw_facing));
        shifted_facing = raw_facing << 24;
        __asm__ volatile("" : "+r"(shifted_facing));
        extra = figure->extra_sprites;
        cursor = extra;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        switch (figure->unit->appearance) {
        case 29:
        case 32:
        case 72:
        case 73:
            local_animation = 4;
            break;
        default:
            local_animation = 0;
        }
        ffta_eur_apply_figure_animation(figure, (u16)local_animation, (int)shifted_facing >> 24, 0);
        ffta_eur_set_sprite_flags(figure->sprite, zero, 0x102);
        /* Keep the sprite-base allocation priority for the pinned compiler. */
        __asm__ volatile("" : : "r"(extra), "r"(extra));
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    }
    case 1: {
        register void **extra;
        register void **cursor;
        register u32 zero;
        register u32 shifted_facing = (u32)(u8)facing << 24;
        /* These empty constraints guide the pinned compiler; they emit no instructions. */
        __asm__ volatile("" : : "r"(shifted_facing));
        extra = figure->extra_sprites;
        cursor = extra;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        __asm__ volatile("" : : "r"(shifted_facing), "r"(shifted_facing));
        ffta_eur_apply_figure_animation(figure, 4, (int)shifted_facing >> 24, 1);
        ffta_eur_set_sprite_flags(figure->sprite, zero, 0x102);
        __asm__ volatile("" : : "r"(extra), "r"(extra));
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    }
    case 2: {
        register void **extra;
        register void **cursor;
        register u32 zero;
        register u32 shifted_facing = (u32)(u8)facing << 24;
        /* These empty constraints guide the pinned compiler; they emit no instructions. */
        __asm__ volatile("" : : "r"(shifted_facing));
        extra = figure->extra_sprites;
        cursor = extra;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        __asm__ volatile("" : : "r"(shifted_facing), "r"(shifted_facing));
        ffta_eur_apply_figure_animation(figure, 64, (int)shifted_facing >> 24, 1);
        ffta_eur_set_sprite_flags(figure->sprite, zero, 0x102);
        __asm__ volatile("" : : "r"(extra), "r"(extra));
        SET_EXTRA_FLAGS(0, 0x102);
        break;
    }
    case 4: {
        register void **cursor;
        register u32 zero;
        register u32 shifted_facing = (u32)(u8)facing << 24;
        __asm__ volatile("" : : "r"(shifted_facing));
        cursor = figure->extra_sprites;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        ffta_eur_apply_figure_animation(figure, 68, (int)shifted_facing >> 24, 1);
        break;
    }
    case 3: {
        register void **cursor;
        register u32 zero;
        register u32 shifted_facing = (u32)(u8)facing << 24;
        __asm__ volatile("" : : "r"(shifted_facing));
        cursor = figure->extra_sprites;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        ffta_eur_apply_figure_animation(figure, 72, (int)shifted_facing >> 24, 1);
        break;
    }
    case 5: {
        register void **extra;
        register void **cursor;
        register u32 zero;
        register u32 shifted_facing = (u32)(u8)facing << 24;
        __asm__ volatile("" : : "r"(shifted_facing));
        extra = figure->extra_sprites;
        cursor = extra;
        zero = 0;
        for (i = 1; i >= 0; cursor++, i--) {
            if (*cursor) {
                ffta_eur_remove_sprite(figure->manager, *cursor);
                *cursor = (void *)zero;
            }
        }
        if (figure->flags & 0x40) {
            ffta_eur_apply_figure_animation(figure, 8, (int)shifted_facing >> 24, 1);
            ffta_eur_set_sprite_flags(figure->sprite, zero, 0x8000);
            __asm__ volatile("" : : "r"(extra), "r"(extra));
            SET_EXTRA_FLAGS(0, 0x8000);
            ffta_eur_finish_sprite(figure->sprite);
        } else {
            ffta_eur_apply_figure_animation(figure, 8, (int)shifted_facing >> 24, 1);
        }
        break;
    }
    default:
        if (item == 0) {
            i = -1;
        } else {
            i = ffta_eur_item_property(item, 3);
            sprite_id = ffta_eur_item_property(item, 9);
            /* Keep the item allocation priority for the pinned compiler. */
            __asm__ volatile("" : : "r"((u32)item), "r"((u32)item));
            palette = ffta_eur_item_property(item, 8);
        }
        switch (i) {
        case 1: case 2: case 3: case 4: case 5: case 6: case 7: case 9:
            i = 1;
            break;
        case 8: case 15:
            i = 2;
            break;
        case 13: case 14:
            i = 3;
            break;
        case 19:
            i = 4;
            break;
        case 10: case 11: case 12: case 16:
            i = 5;
            break;
        case 18:
            i = 6;
            break;
        case 17:
            i = 7;
            break;
        default:
            i = 0;
        }
        switch (mode) {
        case 6:
            sprite_animation = 0;
            switch (i) {
            case 1: work.animation = 80; break;
            case 2: work.animation = 92; break;
            case 3: work.animation = 104; break;
            case 4: work.animation = 112; break;
            case 5: work.animation = 116; break;
            default: work.animation = 48; break;
            }
            break;
        case 7:
            sprite_animation = 4;
            switch (i) {
            case 1: work.animation = 84; break;
            case 2: work.animation = 96; break;
            case 3: work.animation = 108; break;
            case 4: work.animation = 112; break;
            case 5: work.animation = 120; break;
            default: work.animation = 52; break;
            }
            break;
        case 8:
            sprite_animation = 8;
            switch (i) {
            case 1: work.animation = 88; break;
            case 2: work.animation = 100; break;
            case 3: work.animation = 112; break;
            case 4: work.animation = 112; break;
            case 5: work.animation = 124; break;
            default: work.animation = 56; break;
            }
            break;
        case 12:
            work.animation = 48;
            sprite_id = 185;
            sprite_animation = 0;
            i = 1;
            palette = 2;
            break;
        case 13:
            work.animation = 48;
            sprite_id = 185;
            sprite_animation = 4;
            i = 1;
            palette = 1;
            break;
        case 14:
        case 15:
            work.animation = 28;
            i = 0;
            break;
        case 16:
            work.animation = 148;
            goto special_sprite;
        case 17:
            work.animation = 152;
        special_sprite:
            i = 1;
            sprite_animation = 16;
            sprite_id = 126;
            if (item == 45)
                sprite_id = 124;
            break;
        }
        {
            /* Match the original argument registers in the pinned Thumb build. */
            register int animation_arg __asm__("r1") = work.animation;
            register int facing_arg __asm__("r2") = facing;
            __asm__ volatile("" : "+r"(animation_arg) : "r"(facing_arg));
            ffta_eur_apply_figure_animation(figure, animation_arg, facing_arg, 1);
        }
        {
            if (i == 0) {
                /* Keep the original loop bound in the pinned Thumb build. */
                register int limit __asm__("r8") = 3;
                int sprite_sum;
                __asm__ volatile("" : "+r"(limit));
                i = 1;
                sprite_sum = work.animation + facing;
                work.sprite = figure->extra_sprites;
                do {
                    /* Preserve the original argument setup order for this build. */
                    register void *manager_arg __asm__("r0") = figure->manager;
                    register int frame_index __asm__("r3") = i - 1;
                    void *created;
                    __asm__ volatile("" : "+r"(manager_arg), "+r"(frame_index));
                    created = ffta_eur_create_sprite(manager_arg, *work.sprite, 1,
                        ffta_eur_extra_sprite_other_frames[frame_index], figure->animation_id,
                        sprite_sum, i);
                    if (created != (void *)-1) {
                        *work.sprite = created;
                        palette = figure->palette;
                        if (mode == 13)
                            palette = 1;
                        if (mode == 12)
                            palette = 2;
                        ffta_eur_set_sprite_palette(created, palette);
                    }
                    work.sprite++;
                    i++;
                } while (i < limit);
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
        }
        break;
    }
}
