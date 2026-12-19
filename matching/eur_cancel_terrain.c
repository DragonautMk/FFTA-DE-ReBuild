/* Independent candidate for EUR 0x08135858. */
typedef signed char s8;
typedef unsigned char u8;

struct ffta_unit {
    u8 unknown_00_fc[0xfd];
    u8 byte_fd;
};

extern u8 ffta_eur_map_position_value(u8 x, u8 z);
extern u8 ffta_eur_map_position_flags(u8 x, u8 z);

int ffta_eur_unit_position_value(struct ffta_unit *unit, s8 x, s8 z)
{
    u8 grid_x = (u8)x;
    u8 grid_z = (u8)z;
    u8 value = ffta_eur_map_position_value(grid_x, grid_z);
    u8 flags = ffta_eur_map_position_flags(grid_x, grid_z);

    if (!(flags & 2) || unit->byte_fd != 2)
        return value;
    return (int)value - 1;
}
