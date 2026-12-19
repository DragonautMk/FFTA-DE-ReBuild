/* Independent candidate for EUR 0x0801DE78. */
typedef unsigned char u8;
typedef unsigned short u16;

struct ffta_map_context {
    u8 unknown_00_03[4];
    u16 *cells;
    u8 width;
};

extern struct ffta_map_context ffta_eur_map_context;

u8 ffta_eur_map_position_flags(u8 x, u8 z)
{
    u8 *row = (u8 *)(ffta_eur_map_context.cells + z * ffta_eur_map_context.width);
    row += 2 * x;
    return row[1];
}
