#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 u_res;
    float u_time;
    float u_chan0;
    float u_chan1;
    float u_chan2;
    float u_chan3;
    float u_chan4;
    float u_chan5;
    float u_moon_phase;
    float u_moon_height;
} ubuf;

const int COUNT = 72;
const vec2 CENTER = vec2(0.620000, 0.500000);
const float RADIUS_A = 0.060000;
const float RADIUS_B = 0.004000;
const float WIDTH = 0.003500;
const float DOT = 0.008750;
const vec4 BACKGROUND = vec4(0.039216, 0.050980, 0.070588, 1.000000);
float sweepAt(int i) {
    if (i < 36) {
        if (i < 18) {
            if (i < 9) {
                if (i < 4) {
                    if (i < 2) {
                        if (i < 1) {
                            return 1.400000;
                        } else {
                            return 1.676507;
                        }
                    } else {
                        if (i < 3) {
                            return 1.417165;
                        } else {
                            return 1.567467;
                        }
                    }
                } else {
                    if (i < 6) {
                        if (i < 5) {
                            return 1.512120;
                        } else {
                            return 1.536044;
                        }
                    } else {
                        if (i < 7) {
                            return 1.587826;
                        } else {
                            if (i < 8) {
                                return 1.449674;
                            } else {
                                return 1.498733;
                            }
                        }
                    }
                }
            } else {
                if (i < 13) {
                    if (i < 11) {
                        if (i < 10) {
                            return 1.561887;
                        } else {
                            return 1.691454;
                        }
                    } else {
                        if (i < 12) {
                            return 1.646357;
                        } else {
                            return 1.453713;
                        }
                    }
                } else {
                    if (i < 15) {
                        if (i < 14) {
                            return 1.698552;
                        } else {
                            return 1.644808;
                        }
                    } else {
                        if (i < 16) {
                            return 1.532545;
                        } else {
                            if (i < 17) {
                                return 1.678064;
                            } else {
                                return 1.530259;
                            }
                        }
                    }
                }
            }
        } else {
            if (i < 27) {
                if (i < 22) {
                    if (i < 20) {
                        if (i < 19) {
                            return 1.593256;
                        } else {
                            return 1.496793;
                        }
                    } else {
                        if (i < 21) {
                            return 1.628113;
                        } else {
                            return 1.566809;
                        }
                    }
                } else {
                    if (i < 24) {
                        if (i < 23) {
                            return 1.598263;
                        } else {
                            return 1.525801;
                        }
                    } else {
                        if (i < 25) {
                            return 1.440729;
                        } else {
                            if (i < 26) {
                                return 1.499141;
                            } else {
                                return 1.548597;
                            }
                        }
                    }
                }
            } else {
                if (i < 31) {
                    if (i < 29) {
                        if (i < 28) {
                            return 1.400095;
                        } else {
                            return 1.448572;
                        }
                    } else {
                        if (i < 30) {
                            return 1.526058;
                        } else {
                            return 1.695525;
                        }
                    }
                } else {
                    if (i < 33) {
                        if (i < 32) {
                            return 1.617022;
                        } else {
                            return 1.485710;
                        }
                    } else {
                        if (i < 34) {
                            return 1.525413;
                        } else {
                            if (i < 35) {
                                return 1.460179;
                            } else {
                                return 1.572776;
                            }
                        }
                    }
                }
            }
        }
    } else {
        if (i < 54) {
            if (i < 45) {
                if (i < 40) {
                    if (i < 38) {
                        if (i < 37) {
                            return 1.694456;
                        } else {
                            return 1.676171;
                        }
                    } else {
                        if (i < 39) {
                            return 1.541083;
                        } else {
                            return 1.630462;
                        }
                    }
                } else {
                    if (i < 42) {
                        if (i < 41) {
                            return 1.578996;
                        } else {
                            return 1.680279;
                        }
                    } else {
                        if (i < 43) {
                            return 1.535925;
                        } else {
                            if (i < 44) {
                                return 1.464629;
                            } else {
                                return 1.608414;
                            }
                        }
                    }
                }
            } else {
                if (i < 49) {
                    if (i < 47) {
                        if (i < 46) {
                            return 1.638791;
                        } else {
                            return 1.484957;
                        }
                    } else {
                        if (i < 48) {
                            return 1.554170;
                        } else {
                            return 1.442759;
                        }
                    }
                } else {
                    if (i < 51) {
                        if (i < 50) {
                            return 1.434316;
                        } else {
                            return 1.490660;
                        }
                    } else {
                        if (i < 52) {
                            return 1.434767;
                        } else {
                            if (i < 53) {
                                return 1.643600;
                            } else {
                                return 1.566168;
                            }
                        }
                    }
                }
            }
        } else {
            if (i < 63) {
                if (i < 58) {
                    if (i < 56) {
                        if (i < 55) {
                            return 1.521393;
                        } else {
                            return 1.661870;
                        }
                    } else {
                        if (i < 57) {
                            return 1.542401;
                        } else {
                            return 1.467497;
                        }
                    }
                } else {
                    if (i < 60) {
                        if (i < 59) {
                            return 1.492803;
                        } else {
                            return 1.452476;
                        }
                    } else {
                        if (i < 61) {
                            return 1.450943;
                        } else {
                            if (i < 62) {
                                return 1.424659;
                            } else {
                                return 1.643269;
                            }
                        }
                    }
                }
            } else {
                if (i < 67) {
                    if (i < 65) {
                        if (i < 64) {
                            return 1.405001;
                        } else {
                            return 1.426417;
                        }
                    } else {
                        if (i < 66) {
                            return 1.423258;
                        } else {
                            return 1.579286;
                        }
                    }
                } else {
                    if (i < 69) {
                        if (i < 68) {
                            return 1.472444;
                        } else {
                            return 1.516421;
                        }
                    } else {
                        if (i < 70) {
                            return 1.498453;
                        } else {
                            if (i < 71) {
                                return 1.510355;
                            } else {
                                return 1.552209;
                            }
                        }
                    }
                }
            }
        }
    }
}

float reachAt(int i) {
    if (i < 36) {
        if (i < 18) {
            if (i < 9) {
                if (i < 4) {
                    if (i < 2) {
                        if (i < 1) {
                            return 0.200000;
                        } else {
                            return 0.300604;
                        }
                    } else {
                        if (i < 3) {
                            return 0.214908;
                        } else {
                            return 0.348189;
                        }
                    }
                } else {
                    if (i < 6) {
                        if (i < 5) {
                            return 0.316281;
                        } else {
                            return 0.230879;
                        }
                    } else {
                        if (i < 7) {
                            return 0.736221;
                        } else {
                            if (i < 8) {
                                return 0.267203;
                            } else {
                                return 0.383989;
                            }
                        }
                    }
                }
            } else {
                if (i < 13) {
                    if (i < 11) {
                        if (i < 10) {
                            return 0.705976;
                        } else {
                            return 0.601099;
                        }
                    } else {
                        if (i < 12) {
                            return 0.630024;
                        } else {
                            return 0.462635;
                        }
                    }
                } else {
                    if (i < 15) {
                        if (i < 14) {
                            return 0.352447;
                        } else {
                            return 0.473797;
                        }
                    } else {
                        if (i < 16) {
                            return 0.540282;
                        } else {
                            if (i < 17) {
                                return 0.738012;
                            } else {
                                return 0.578719;
                            }
                        }
                    }
                }
            }
        } else {
            if (i < 27) {
                if (i < 22) {
                    if (i < 20) {
                        if (i < 19) {
                            return 0.626874;
                        } else {
                            return 0.679797;
                        }
                    } else {
                        if (i < 21) {
                            return 0.331955;
                        } else {
                            return 0.591114;
                        }
                    }
                } else {
                    if (i < 24) {
                        if (i < 23) {
                            return 0.370298;
                        } else {
                            return 0.454965;
                        }
                    } else {
                        if (i < 25) {
                            return 0.431815;
                        } else {
                            if (i < 26) {
                                return 0.365983;
                            } else {
                                return 0.395834;
                            }
                        }
                    }
                }
            } else {
                if (i < 31) {
                    if (i < 29) {
                        if (i < 28) {
                            return 0.713024;
                        } else {
                            return 0.567450;
                        }
                    } else {
                        if (i < 30) {
                            return 0.736846;
                        } else {
                            return 0.365400;
                        }
                    }
                } else {
                    if (i < 33) {
                        if (i < 32) {
                            return 0.397284;
                        } else {
                            return 0.626890;
                        }
                    } else {
                        if (i < 34) {
                            return 0.516092;
                        } else {
                            if (i < 35) {
                                return 0.540224;
                            } else {
                                return 0.556924;
                            }
                        }
                    }
                }
            }
        }
    } else {
        if (i < 54) {
            if (i < 45) {
                if (i < 40) {
                    if (i < 38) {
                        if (i < 37) {
                            return 0.345566;
                        } else {
                            return 0.642663;
                        }
                    } else {
                        if (i < 39) {
                            return 0.329753;
                        } else {
                            return 0.644155;
                        }
                    }
                } else {
                    if (i < 42) {
                        if (i < 41) {
                            return 0.544566;
                        } else {
                            return 0.304821;
                        }
                    } else {
                        if (i < 43) {
                            return 0.490626;
                        } else {
                            if (i < 44) {
                                return 0.436299;
                            } else {
                                return 0.570079;
                            }
                        }
                    }
                }
            } else {
                if (i < 49) {
                    if (i < 47) {
                        if (i < 46) {
                            return 0.371713;
                        } else {
                            return 0.560707;
                        }
                    } else {
                        if (i < 48) {
                            return 0.454528;
                        } else {
                            return 0.567101;
                        }
                    }
                } else {
                    if (i < 51) {
                        if (i < 50) {
                            return 0.278788;
                        } else {
                            return 0.597662;
                        }
                    } else {
                        if (i < 52) {
                            return 0.392119;
                        } else {
                            if (i < 53) {
                                return 0.200263;
                            } else {
                                return 0.685515;
                            }
                        }
                    }
                }
            }
        } else {
            if (i < 63) {
                if (i < 58) {
                    if (i < 56) {
                        if (i < 55) {
                            return 0.468144;
                        } else {
                            return 0.641298;
                        }
                    } else {
                        if (i < 57) {
                            return 0.560614;
                        } else {
                            return 0.590028;
                        }
                    }
                } else {
                    if (i < 60) {
                        if (i < 59) {
                            return 0.457169;
                        } else {
                            return 0.247714;
                        }
                    } else {
                        if (i < 61) {
                            return 0.350781;
                        } else {
                            if (i < 62) {
                                return 0.381505;
                            } else {
                                return 0.207488;
                            }
                        }
                    }
                }
            } else {
                if (i < 67) {
                    if (i < 65) {
                        if (i < 64) {
                            return 0.680813;
                        } else {
                            return 0.252386;
                        }
                    } else {
                        if (i < 66) {
                            return 0.322094;
                        } else {
                            return 0.616340;
                        }
                    }
                } else {
                    if (i < 69) {
                        if (i < 68) {
                            return 0.450255;
                        } else {
                            return 0.451386;
                        }
                    } else {
                        if (i < 70) {
                            return 0.409222;
                        } else {
                            if (i < 71) {
                                return 0.366307;
                            } else {
                                return 0.496845;
                            }
                        }
                    }
                }
            }
        }
    }
}

vec4 paletteAt(float t) {
    t = clamp(t, 0.0, 1.0);
    vec4 c0 = vec4(1.000000, 1.000000, 1.000000, 1.000000);
    vec4 c1 = vec4(0.243137, 0.941176, 0.627451, 1.000000);
    vec4 c2 = vec4(0.000000, 0.784314, 0.627451, 1.000000);
    vec4 c3 = vec4(0.000000, 0.627451, 0.815686, 1.000000);
    vec4 c4 = vec4(0.039216, 0.164706, 0.352941, 1.000000);
    float p = t * 4.000000;
    if (p < 1) return mix(c0, c1, p - 0.0);
    if (p < 2) return mix(c1, c2, p - 1.0);
    if (p < 3) return mix(c2, c3, p - 2.0);
    if (p < 4) return mix(c3, c4, p - 3.0);
    return c4;
}


float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float sdSegment(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-9), 0.0, 1.0);
    return length(pa - ba * h);
}

float strokeDistance(vec2 q, int index, float scale, float extraReach) {
    float r = (RADIUS_A + RADIUS_B * float(index)) * scale;
    vec2 begin = vec2(0.0, r);
    vec2 end = vec2(reachAt(index) + extraReach, r);
    float d = sdSegment(q, begin, end);
    float angle = abs(atan(q.y, q.x));
    if (angle >= 1.5707963 && angle <= 1.5707963 + sweepAt(index)) {
        d = min(d, abs(length(q) - abs(r)));
    }
    return d;
}

void consider(float indexF, vec2 q, float scale, float extraReach, inout float best, inout int bestIndex) {
    if (indexF < 0.0 || indexF > float(COUNT - 1)) {
        return;
    }
    int index = int(floor(indexF));
    float d = strokeDistance(q, index, scale, extraReach);
    if (d < best) {
        best = d;
        bestIndex = index;
    }
}

vec3 shade(vec2 px) {
    float unit = min(ubuf.u_res.x, ubuf.u_res.y);
    vec2 centered = (px - CENTER * ubuf.u_res) / unit;

    float e0 = 0.0;
    float e1 = 0.0;
    float e2 = 0.0;
    float e3 = ubuf.u_chan3;
    float e4 = 0.0;
    float e5 = 0.0;

    float rot = e2 * 0.2;
    float cr = cos(rot);
    float sr = sin(rot);
    vec2 q = vec2(cr * centered.x - sr * centered.y, sr * centered.x + cr * centered.y);
    q.y -= e0 * 0.02 * sin(q.x * 8.0 + ubuf.u_time * 1.5);

    float scale = 1.0 + e3 * 0.05;
    float extraReach = e1 * 0.2;

    float indexH = (q.y / scale - RADIUS_A) / RADIUS_B;
    float indexUp = (length(q) / scale - RADIUS_A) / RADIUS_B;
    float indexDown = (-length(q) / scale - RADIUS_A) / RADIUS_B;

    float best = 1e9;
    int bestIndex = 0;
    consider(indexH - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexH, q, scale, extraReach, best, bestIndex);
    consider(indexH + 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexUp - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexUp, q, scale, extraReach, best, bestIndex);
    consider(indexUp + 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexDown - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexDown, q, scale, extraReach, best, bestIndex);
    consider(indexDown + 1.0, q, scale, extraReach, best, bestIndex);

    // The distance field jumps where a bar hands over to its arc, and an
    // unclamped fwidth then paints the whole scanline at half coverage. Cap the
    // width at two pixels and drop the pixels that found no bar at all.
    float aa = min(fwidth(best) * 1.5, 2.0 / unit) + 1e-5;
    float cover = best < 1e8 ? 1.0 - smoothstep(WIDTH - aa, WIDTH + aa, best) : 0.0;

    float rEnd = (RADIUS_A + RADIUS_B * float(bestIndex)) * scale;
    vec2 dotCenter = vec2(reachAt(bestIndex) + extraReach, rEnd);
    float dotCover = 1.0 - smoothstep(-aa, aa, length(q - dotCenter) - DOT);
    if (DOT > 0.0) {
        cover = max(cover, dotCover);
    }

    float t = (float(bestIndex) + e4 * 3.0) / float(COUNT - 1);
    vec3 ink = paletteAt(t).rgb * clamp(1.0 + e5, 0.0, 3.0);

    vec2 uv = px / ubuf.u_res;
    float grain = hash21(floor(px * 0.75)) * 0.02;
    vec3 bg = BACKGROUND.rgb * (0.85 + 0.30 * (1.0 - uv.y)) + grain;
    vec3 canvas = bg;
    return mix(canvas, ink, cover);
}

void main() {
    vec2 px = vec2(gl_FragCoord.x, ubuf.u_res.y - gl_FragCoord.y);
    vec3 rgb = shade(px);
    fragColor = vec4(rgb, 1.0) * ubuf.qt_Opacity;
}
