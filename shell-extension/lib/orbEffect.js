import Cogl from 'gi://Cogl';
import GObject from 'gi://GObject';
import Shell from 'gi://Shell';

const DECLARATIONS = `
uniform float phase;
uniform float level;
uniform float warmth;

// How far the edge is from the middle in a direction.
float edge(float angle) {
    float waves = sin(3.0 * angle + 1.7 * phase)
        + 0.7 * sin(5.0 * angle - 2.3 * phase + 1.0)
        + 0.5 * sin(2.0 * angle + 1.1 * phase + 2.0);
    return 0.50 + 0.012 * sin(1.6 * phase) + 0.10 * level
        + (0.007 + 0.034 * level) * waves;
}

float depth(vec2 at) {
    return edge(atan(at.y, at.x)) - length(at);
}
`;

const CODE = `
vec2 at = 2.0 * cogl_tex_coord_in[0].xy - 1.0;
float inside = depth(at);
float cover = smoothstep(-0.012, 0.012, inside);

// Two slow lights wander through the sky inside.
vec2 first = 0.30 * vec2(cos(0.7 * phase), sin(0.9 * phase)) + vec2(0.05, -0.20);
vec2 second = 0.26 * vec2(sin(0.6 * phase), cos(0.8 * phase)) + vec2(0.0, 0.32);
float light = exp(-7.0 * dot(at - first, at - first));
float dark = exp(-6.0 * dot(at - second, at - second));

vec3 calm = mix(vec3(0.33, 0.78, 1.00), vec3(0.20, 0.55, 1.00), smoothstep(-0.5, 0.5, at.y));
calm = mix(calm, vec3(0.45, 0.95, 1.00), 0.85 * light);
calm = mix(calm, vec3(0.24, 0.32, 0.98), 0.80 * dark);
vec3 warm = mix(vec3(1.00, 0.80, 0.36), vec3(1.00, 0.55, 0.20), smoothstep(-0.5, 0.5, at.y));
warm = mix(warm, vec3(1.00, 0.93, 0.62), 0.85 * light);
vec3 color = mix(calm, warm, warmth);

// A bright, soft skin like that of a soap bubble.
float skin = exp(-11.0 * max(inside, 0.0));
color = mix(color, vec3(0.95, 1.0, 1.0), 0.92 * skin);
float gleam = exp(-60.0 * dot(at - vec2(-0.18, -0.27), at - vec2(-0.18, -0.27)));
color = mix(color, vec3(1.0), 0.55 * gleam);

// Nothing may be left of the glow at the border of the square.
float fade = 1.0 - smoothstep(0.80, 1.0, length(at));
float glow = (0.30 + 0.45 * level) * exp(-8.0 * max(-inside, 0.0)) * fade;
float shadow = 0.28 * exp(-9.0 * max(-depth(at - vec2(0.0, 0.07)), 0.0)) * fade;
vec3 glowing = mix(vec3(0.25, 0.68, 1.0), vec3(1.0, 0.68, 0.25), warmth);

vec4 around = vec4(glowing * glow, glow) + vec4(0.0, 0.03, 0.12, 1.0) * shadow * (1.0 - glow);
cogl_color_out = mix(around, vec4(color, 1.0), cover) * cogl_color_in.a;
`;

/**
 * Paints the orb on the graphics card: a round drop of sky whose edge gets
 * wavy with the voice.
 */
export const OrbEffect = GObject.registerClass(
class DickdiveOrbEffect extends Shell.GLSLEffect {
    _init(params) {
        super._init(params);
        this._places = {};
        for (const name of ['phase', 'level', 'warmth'])
            this._places[name] = this.get_uniform_location(name);
    }

    vfunc_build_pipeline() {
        this.add_glsl_snippet(Cogl.SnippetHook.FRAGMENT, DECLARATIONS, CODE, true);
    }

    /** Takes any of phase, level and warmth. */
    paintWith(values) {
        for (const [name, value] of Object.entries(values))
            this.set_uniform_float(this._places[name], 1, [value]);
        this.queue_repaint();
    }
});
