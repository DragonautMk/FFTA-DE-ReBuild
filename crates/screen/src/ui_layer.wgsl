struct Params {
    rect:vec4f, clip:vec4f, world_view:vec4f, flags:vec4f,
    grid_strength:f32, gain:f32, gamma:f32, tint:f32,
    stripe_d:f32, row_d:f32, bgr:f32, scale_mode:f32,
    // HD pictures (gba_core::hd): on, scale, cells per row, rows per layer of the atlas.
    hd:vec4f,
}
@group(0) @binding(0) var ui:texture_2d<u32>;
@group(0) @binding(1) var world:texture_2d<u32>;
@group(0) @binding(2) var colors:texture_2d<f32>;
@group(0) @binding(3) var<uniform> P:Params;
@group(0) @binding(4) var coordinates:texture_2d<u32>;
@group(0) @binding(5) var hd_values:texture_2d<u32>;
@group(0) @binding(6) var hd_atlas:texture_2d_array<f32>;
// The screen's HD values below the layer: value, effect, lower value (see grid.wgsl).
@group(0) @binding(7) var screen_hd:texture_2d<u32>;
// When P.flags.w is 2: in a blend where both layers have a picture, the value of the lower one.
@group(0) @binding(8) var screen_below:texture_2d<u32>;
// The fade or blend of `effect` (gba_core::hd::effect) applied to an HD color, with `other`
// for the other layer of a blend.
fn hd_effect(effect:u32, rgb:vec3f, other:vec3f)->vec3f {
    let weight=f32((effect>>15u)&31u)/16.;
    let other_weight=f32((effect>>20u)&31u)/16.;
    switch((effect>>25u)&3u) {
        case 1u: {return min(rgb*weight+other*other_weight,vec3f(1.));}
        case 2u: {return rgb+(vec3f(1.)-rgb)*weight;}
        case 3u: {return rgb-rgb*weight;}
        default: {return rgb;}
    }
}
fn rgb555(color:u32)->vec3f {
    return vec3f(f32(color&31u),f32((color>>5u)&31u),f32((color>>10u)&31u))/31.;
}
// The texel of the atlas for HD value `value`, at `inside_in` within its game pixel.
fn hd_texel(value:u32, inside_in:vec2f)->vec4f {
    let cell=(value>>6u)&0x3fffffu;
    var inside=inside_in;
    if(((value>>28u)&1u)!=0u) {inside.x=1.-inside.x;}
    if(((value>>29u)&1u)!=0u) {inside.y=1.-inside.y;}
    let per_row=u32(P.hd.z);
    let per_layer=per_row*u32(P.hd.w);
    let at_layer=cell%per_layer;
    let side=8.*P.hd.y;
    let origin=vec2f(f32(at_layer%per_row),f32(at_layer/per_row))*side;
    let t=vec2f(f32(value&7u),f32((value>>3u)&7u))+inside;
    let at=vec2i(origin+min(t*P.hd.y,vec2f(side-0.5)));
    return textureLoad(hd_atlas,at,i32(cell/per_layer),0);
}
// The world below the layer at screen texel `texel`: its HD picture, with its own fade or
// blend, where the screen has one; otherwise its game color `raw`.
fn world_color(texel:vec2i, inside:vec2f, raw:u32)->vec3f {
    let game=rgb555(raw);
    if(P.flags.w<0.5 || any(texel>=vec2i(textureDimensions(screen_hd)))) {return game;}
    let values=textureLoad(screen_hd,texel,0);
    if((values.r>>31u)==0u) {return game;}
    let hd=hd_texel(values.r,inside);
    var other=rgb555(values.g);
    var lower_value=0u;
    if(P.flags.w>1.5) {lower_value=textureLoad(screen_below,texel,0).r;}
    if((lower_value>>31u)!=0u) {
        let lower=hd_texel(lower_value,inside);
        other=mix(other,lower.rgb,lower.a);
    }
    return mix(game,hd_effect(values.g,hd.rgb,other),hd.a);
}
// The HD picture of UI value `pair` (value, effect) over `base`; `inside` is the position
// inside the texel. `data` holds the weights of a pixel blended with `world` below the layer.
fn hd_over(pair:vec2u, inside:vec2f, base:vec3f, data:vec4u, world:vec3f)->vec3f {
    let hd=hd_texel(pair.x,inside);
    var rgb=hd_effect(pair.y,hd.rgb,rgb555(pair.y));
    if(data.z!=16u || data.w!=0u) {
        rgb=min(rgb*f32(data.z)/16.+world*f32(data.w)/16.,vec3f(1.));
    }
    return mix(base,rgb,hd.a);
}
@vertex fn vs_main(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    var p=array<vec2f,3>(vec2f(-1.,-1.),vec2f(3.,-1.),vec2f(-1.,3.));
    return vec4f(p[i],0.,1.);
}
fn mixed_color(data:vec4u, raw:u32)->vec3f {
    let front=data.x|(data.y<<8u);
    var mixed=0u;
    for(var shift=0u;shift<=10u;shift+=5u) {
        let lane=select(1u,2u,shift==5u);
        let limit=select(31u,63u,shift==5u);
        let value=min(limit,((((front>>shift)&31u)*lane*data.z+((raw>>shift)&31u)*lane*data.w+8u)>>4u))/lane;
        mixed|=value<<shift;
    }
    return textureLoad(colors,vec2i(i32(mixed&255u),i32(mixed>>8u)),0).rgb;
}
// Neighbouring grid apertures belong to native UI texels, independently of
// the world zoom. Resolve each texel's backdrop at its relocated centre.
fn fetch(x:i32, y:i32)->vec3f {
    let texel=clamp(vec2i(x,y),vec2i(0),vec2i(479,159));
    let pos=P.rect.xy+(vec2f(texel)+vec2f(0.5))*P.rect.zw/vec2f(480.,160.);
    let wp=P.world_view.xy+(pos-P.clip.xy)/P.clip.zw*P.world_view.zw;
    let wc=clamp(vec2i(floor(wp)),vec2i(0),vec2i(textureDimensions(world))-vec2i(1));
    return mixed_color(textureLoad(ui,texel,0),textureLoad(world,wc,0).r);
}
// Reconstruct each neighbouring UI texel with its HD picture and backdrop
// before applying the grid, using the current position within that texel.
fn fetch_grid(x:i32, y:i32, p:vec2f)->vec3f {
    if(P.hd.x<0.5 && P.flags.w<0.5) {return fetch(x,y);}
    let texel=clamp(vec2i(x,y),vec2i(0),vec2i(479,159));
    let local=vec2f(texel)+fract(p);
    let pos=P.rect.xy+local*P.rect.zw/vec2f(480.,160.);
    let wp=P.world_view.xy+(pos-P.clip.xy)/P.clip.zw*P.world_view.zw;
    let wc=clamp(vec2i(floor(wp)),vec2i(0),vec2i(textureDimensions(world))-vec2i(1));
    let data=textureLoad(ui,texel,0);
    let raw=textureLoad(world,wc,0).r;
    let blended=data.z!=16u || data.w!=0u;
    var color=mixed_color(data,raw);
    var world_rgb=rgb555(raw);
    if(blended && P.flags.w>0.5) {world_rgb=world_color(wc,fract(wp),raw);}
    var pair=vec2u(0u);
    if(P.hd.x>0.5) {pair=textureLoad(hd_values,texel,0).rg;}
    if((pair.x>>31u)!=0u) {
        color=hd_over(pair,fract(p),color,data,world_rgb);
    } else if(blended) {
        color=clamp(color+(world_rgb-rgb555(raw))*f32(data.w)/16.,vec3f(0.),vec3f(1.));
    }
    return color;
}
@fragment fn fs_main(@builtin(position) pos:vec4f)->@location(0) vec4f {
    let at=vec2i(pos.xy)-vec2i(P.flags.yz);
    let extent=i32(textureDimensions(coordinates).x);
    if(any(at<vec2i(0)) || any(at>=vec2i(extent))) {discard;}
    let xc=textureLoad(coordinates,vec2i(at.x,0),0).rg;
    let yc=textureLoad(coordinates,vec2i(at.y,1),0).rg;
    if(xc.x==0xffffffffu || yc.x==0xffffffffu) {discard;}
    let data=textureLoad(ui,vec2i(i32(xc.x),i32(yc.x)),0);
    if(data.z==0u && data.w==16u) {discard;}
    let raw=textureLoad(world,vec2i(i32(xc.y),i32(yc.y)),0).r;
    let scale=P.rect.zw/vec2f(480.,160.);
    let p=(pos.xy-P.rect.xy)/scale;
    var color=mixed_color(data,raw);
    let blended=data.z!=16u || data.w!=0u;
    // A see-through pixel mixes with the world below, in HD where the screen has it.
    var world_rgb=rgb555(raw);
    if(blended && P.flags.w>0.5) {
        let wp=P.world_view.xy+(pos.xy-P.clip.xy)/P.clip.zw*P.world_view.zw;
        world_rgb=world_color(vec2i(i32(xc.y),i32(yc.y)),fract(wp),raw);
    }
    var pair=vec2u(0u);
    if(P.hd.x>0.5) {pair=textureLoad(hd_values,vec2i(i32(xc.x),i32(yc.x)),0).rg;}
    if((pair.x>>31u)!=0u) {
        color=hd_over(pair,fract(p),color,data,world_rgb);
    } else if(blended) {
        color=clamp(color+(world_rgb-rgb555(raw))*f32(data.w)/16.,vec3f(0.),vec3f(1.));
    }
    var rgb=apply_grid(color,p,scale);
    if(P.flags.x>0.5) {
        rgb=select(pow((rgb+vec3f(0.055))/1.055,vec3f(2.4)),rgb/12.92,rgb<=vec3f(0.04045));
    }
    return vec4f(rgb,1.);
}
