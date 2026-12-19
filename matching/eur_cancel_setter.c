/* Independent candidate for EUR 0x0809D580; see ORIGINAL_CODE_WORKFLOW.md. */
typedef signed char s8;
typedef unsigned char u8;
typedef unsigned short u16;

struct ffta_unit {
    u8 unknown_00_f5[0xf6];
    s8 grid_x;
    s8 grid_z;
};

struct ffta_figure {
    struct ffta_unit *unit;
    u8 unknown_04_07[4];
    u16 world_x;
    u16 world_height;
    u16 world_z;
};

extern int ffta_eur_figure_height(struct ffta_figure *figure, s8 x, s8 z);

void ffta_eur_set_figure_grid_position(struct ffta_figure *figure, s8 x, s8 z)
{
    figure->world_x = (u16)(32 * (int)x + 16);
    figure->world_z = (u16)(32 * (int)z + 16);
    figure->world_height = (u16)((unsigned)ffta_eur_figure_height(figure, x, z) * 16u);
    figure->unit->grid_x = x;
    figure->unit->grid_z = z;
}
