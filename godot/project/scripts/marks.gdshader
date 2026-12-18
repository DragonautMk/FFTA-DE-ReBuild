// The colored cells of the battle map. The sheet has the numbers of the colors as greys, because the original turns
// the colors round. It adds 14/16 of the color to 9/16 of the map (BLDALPHA 090E).
shader_type canvas_item;
render_mode blend_premul_alpha;

uniform vec3 colors[16];
// Draws only where this picture has something, if `masked`.
uniform sampler2D mask : filter_nearest;
uniform bool masked = false;

varying vec2 place;

void vertex() {
	place = VERTEX;
}

void fragment() {
	vec4 grey = texture(TEXTURE, UV);
	int number = int(round(grey.r * 15.0));
	bool shown = grey.a > 0.5 && (!masked || texelFetch(mask, ivec2(floor(place)), 0).a > 0.5);
	COLOR = shown ? vec4(colors[number] * 14.0 / 16.0, 7.0 / 16.0) : vec4(0.0);
}
