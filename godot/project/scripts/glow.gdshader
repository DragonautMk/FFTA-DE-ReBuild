// The light of a unit that teleports: its colors are added to what is already there (BLDCNT 3348). `share` is how much
// of the unit and how much of the rest to take.
shader_type canvas_item;
render_mode blend_premul_alpha;

uniform vec2 share = vec2(0.0, 1.0);

void fragment() {
	vec4 own = texture(TEXTURE, UV);
	COLOR = own.a > 0.5 ? vec4(own.rgb * share.x, 1.0 - share.y) : vec4(0.0);
}
