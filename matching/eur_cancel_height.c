/* Independent candidate for EUR 0x0809D334. */
typedef signed char s8;

struct ffta_unit;

struct ffta_figure {
    struct ffta_unit *unit;
};

extern int ffta_eur_unit_position_value(struct ffta_unit *unit, s8 x, s8 z);

int ffta_eur_figure_height(struct ffta_figure *figure, s8 x, s8 z)
{
    return ffta_eur_unit_position_value(figure->unit, x, z);
}
