/* Independent candidate for EUR 0x0809ACF8. */
typedef unsigned char u8;
typedef signed char s8;
typedef unsigned short u16;
typedef unsigned int u32;

struct ffta_figure {
    void *unit;
    u8 unknown_04_1e[0x1b];
    u8 facing;
    u8 fixed_facing;
    u8 unknown_21_2f[0x0f];
    u32 flags;
    u16 animation_id;
    u16 requested_animation;
    u8 unknown_38_3f[8];
    void *manager;
    void *sprite;
    void *effect;
};

extern u16 ffta_eur_animation_frame(u16 id);
extern u8 ffta_eur_unit_animation_variant(void *unit);
extern u32 ffta_eur_unit_job_flags(void *unit, u16 selector);
extern void *ffta_eur_create_sprite(void *manager, void *sprite, int mode, u16 frame,
                                    u16 id, int animation, int layer);
extern void ffta_eur_set_figure_flags(struct ffta_figure *figure, u16 value, u16 mask);
extern void ffta_eur_bind_sprite(void *manager, void *sprite);
extern void *ffta_eur_create_effect(void *manager);
extern void ffta_eur_init_effect(void *effect, u16 value, u16 mode);
extern void ffta_eur_effect_mode(void *effect, u16 mode);
extern void ffta_eur_effect_enable(void *effect, u16 enabled);

static inline u8 ffta_eur_fixed_animation_direction(void *unit)
{
    if (ffta_eur_unit_job_flags(unit, 40) & 2)
        return 1;
    return 0;
}

void ffta_eur_apply_figure_animation(struct ffta_figure *figure, int input_animation,
                                     int input_facing, int use_flags)
{
    /* The original helper narrows these incoming values at entry. */
    u16 animation = (u16)input_animation;
    s8 facing = (s8)input_facing;
    u16 frame = ffta_eur_animation_frame(figure->animation_id);

    figure->requested_animation = animation;
    if (use_flags && animation == 0) {
        u32 flags = figure->flags;
        if (flags & 0x08)
            animation = 12;
        if (flags & 0x10) {
            if (ffta_eur_unit_animation_variant(figure->unit))
                animation = 12;
            else
                animation = 20;
        }
        flags = figure->flags;
        if (flags & 0x800) {
            if (flags & 0x20)
                animation = 12;
            else
                animation = 128;
        }
        {
            u32 mask = 0x400;
            mask &= flags;
            if (mask)
                animation = 140;
        }
    }
    figure->facing = facing;
    if (ffta_eur_fixed_animation_direction(figure->unit))
        facing = figure->fixed_facing;
    figure->sprite = ffta_eur_create_sprite(figure->manager, figure->sprite, 0, frame,
                                            figure->animation_id, animation + facing, 0);
    if (use_flags && animation == 0) {
        if (figure->flags & 0x100)
            ffta_eur_set_figure_flags(figure, 0, 0x1000);
        else if (figure->flags & 0x200)
            ffta_eur_set_figure_flags(figure, 0, 0x4000);
    }
    ffta_eur_bind_sprite(figure->manager, figure->sprite);
    if (!figure->effect) {
        figure->effect = ffta_eur_create_effect(figure->manager);
        ffta_eur_init_effect(figure->effect, 0x148, 0);
        ffta_eur_effect_mode(figure->effect, 2);
        ffta_eur_effect_enable(figure->effect, 1);
    }
}
