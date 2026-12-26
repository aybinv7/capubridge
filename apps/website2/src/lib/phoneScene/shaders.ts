const PLACE = `
uniform mat4 uViewProjection;
uniform vec2 uScale;
uniform vec2 uOffset;

vec4 place(vec4 world) {
  vec4 clip = uViewProjection * world;
  clip.xy = clip.xy * uScale + uOffset * clip.w;
  clip.z = 0.0;
  return clip;
}
`;

const COLOR = `
vec3 toLinear(vec3 c) { return pow(c, vec3(2.2)); }
vec3 toScreen(vec3 c) { return pow(c / (1.0 + 0.18 * c), vec3(1.0 / 2.2)); }

float roundedBox(vec2 p, vec2 halfSize, float radius) {
  vec2 q = abs(p) - halfSize + radius;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
}
`;

export const deskVertex = `#version 300 es
in vec2 position;
uniform vec2 uScale;
uniform vec2 uOffset;
out vec2 vUv;

void main() {
  vUv = position * 0.5 + 0.5;
  gl_Position = vec4(position * uScale + uOffset, 0.0, 1.0);
}
`;

/** The dim desk plus the light the picture throws on it from where it is now. */
export const deskFragment = `#version 300 es
precision highp float;
uniform sampler2D tDesk;
uniform sampler2D tLightHome;
uniform sampler2D tLightA;
uniform sampler2D tLightB;
uniform float uBlend;
uniform float uHome;
uniform float uSideFade;
uniform float uShown;
in vec2 vUv;
out vec4 color;
${COLOR}

float grain(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453) - 0.5; }

void main() {
  vec4 desk = texture(tDesk, vUv);
  vec3 light = mix(toLinear(texture(tLightA, vUv).rgb), toLinear(texture(tLightB, vUv).rgb), uBlend);
  light += toLinear(texture(tLightHome, vUv).rgb) * uHome;
  vec3 sum = toLinear(desk.rgb) * 0.8 + light * 1.15;

  float side = smoothstep(0.0, uSideFade, vUv.x) * smoothstep(0.0, uSideFade, 1.0 - vUv.x);
  float fade = side * smoothstep(1.0, 0.9, vUv.y) * uShown;
  vec3 shown = toScreen(sum) + grain(gl_FragCoord.xy) * 0.012 * desk.a;
  color = vec4(max(shown, 0.0) * fade, desk.a * fade);
}
`;

export const screenVertex = `#version 300 es
in vec2 position;
uniform mat4 uModel;
uniform vec2 uSize;
out vec2 vUv;
out vec2 vWindow;
${PLACE}

void main() {
  vUv = position * 0.5 + 0.5;
  vec4 clip = uViewProjection * uModel * vec4(position * 0.5 * uSize, 0.0, 1.0);
  vWindow = clip.xy / clip.w;
  gl_Position = place(uModel * vec4(position * 0.5 * uSize, 0.0, 1.0));
}
`;

export const phoneFragment = `#version 300 es
precision highp float;
uniform sampler2D tViewer;
uniform sampler2D tChoose;
uniform sampler2D tSent;
uniform vec2 uSize;
uniform float uSheet;
uniform float uTap;
uniform float uSent;
uniform float uShown;
in vec2 vUv;
out vec4 color;
${COLOR}

const float SHEET_HEIGHT = 250.0 / 773.0;
const vec2 ROW_CENTER = vec2(0.5, 0.40);
const vec2 ROW_HALF = vec2(0.427, 0.1);

vec4 sheetAt(sampler2D sheet, vec2 uv) {
  if (uv.y < 0.0 || uv.y > 1.0) return vec4(0.0);
  return texture(sheet, uv);
}

void main() {
  float edge = roundedBox((vUv - 0.5) * uSize, uSize * 0.5, 0.115);
  float inside = 1.0 - smoothstep(-fwidth(edge), 0.0, edge);

  vec3 shown = texture(tViewer, vUv).rgb * mix(1.0, 0.42, uSheet);
  float leaving = smoothstep(0.0, 0.5, uSent);
  float entering = smoothstep(0.5, 1.0, uSent);
  vec2 sheetUv = vec2(vUv.x, vUv.y / SHEET_HEIGHT + (1.0 - uSheet + leaving) * 1.05);
  vec4 choose = sheetAt(tChoose, sheetUv);
  vec4 sent = sheetAt(tSent, vec2(vUv.x, vUv.y / SHEET_HEIGHT + (1.0 - entering) * 0.45));

  float row = smoothstep(0.006, 0.0, roundedBox((sheetUv - ROW_CENTER) * vec2(1.0, 0.708), ROW_HALF * vec2(1.0, 0.708), 0.045));
  float ripple = smoothstep(uTap * 0.62, uTap * 0.62 - 0.08, length((sheetUv - vec2(0.42, 0.40)) * vec2(1.0, 0.7)));
  choose.rgb *= 1.0 - row * ripple * 0.16 * step(0.001, uTap);

  vec4 paper = mix(choose, sent, step(0.5, uSent));
  shown = shown * (1.0 - paper.a) + paper.rgb * 0.94;
  color = vec4(shown * inside * uShown, 0.0);
}
`;

export const laptopFragment = `#version 300 es
precision highp float;
uniform sampler2D tIdle;
uniform sampler2D tArrived;
uniform vec2 uSize;
uniform float uAwake;
uniform float uOpened;
uniform float uCard;
uniform float uShown;
uniform mat3 uPhoneFromWindow;
uniform vec2 uPhoneBody;
in vec2 vUv;
in vec2 vWindow;
out vec4 color;
${COLOR}

void main() {
  float edge = roundedBox((vUv - 0.5) * uSize, uSize * 0.5, 0.05);
  float inside = 1.0 - smoothstep(-fwidth(edge), 0.0, edge);

  float cardSide = step(0.5, vUv.x) * step(vUv.y, 0.42);
  vec2 cardUv = vec2(vUv.x, vUv.y + (1.0 - uCard) * 0.07);
  vec3 idle = texture(tIdle, vUv).rgb;
  vec3 arrived = texture(tArrived, mix(vUv, cardUv, cardSide)).rgb;
  vec3 shown = mix(idle, arrived, mix(uOpened, uCard, cardSide));

  vec3 onPhone = uPhoneFromWindow * vec3(vWindow, 1.0);
  float phoneEdge = roundedBox(onPhone.xy / onPhone.z, uPhoneBody * 0.5, 0.14);
  float free = smoothstep(-fwidth(phoneEdge), 0.0, phoneEdge);

  color = vec4(shown * mix(0.34, 1.0, uAwake) * inside * free * uShown, 0.0);
}
`;

export const pictureVertex = `#version 300 es
in vec2 position;
uniform mat4 uModel;
uniform float uWidth;
uniform float uBend;
uniform float uSway;
out vec2 vPlace;
out float vLift;
${PLACE}

const float REACH = 1.7;

void main() {
  vPlace = position * REACH;
  vec2 flat_ = vPlace * vec2(0.5, 0.66667);
  float along = flat_.x * 0.8 + flat_.y * 0.6;
  float lift = uBend * (along * along - 0.12) + uBend * 0.16 * sin(along * 5.0 + uSway);
  vLift = uBend * (2.0 * along + 0.8 * cos(along * 5.0 + uSway));
  gl_Position = place(uModel * vec4(flat_ * uWidth, lift * uWidth, 1.0));
}
`;

/** The picture, and around it the glow of something that gives light. */
export const pictureFragment = `#version 300 es
precision highp float;
uniform sampler2D tPicture;
uniform float uHeight;
uniform float uRadius;
uniform float uVisible;
in vec2 vPlace;
in float vLift;
out vec4 color;
${COLOR}

void main() {
  vec2 p = vPlace * vec2(0.5, 0.66667);
  float edge = roundedBox(p, vec2(0.5, 0.66667), uRadius);
  float inside = 1.0 - smoothstep(-fwidth(edge), 0.0, edge);
  vec2 uv = vPlace * 0.5 + 0.5;
  vec3 picture = toLinear(texture(tPicture, clamp(uv, 0.0, 1.0)).rgb);
  picture *= 1.0 + uHeight * 0.55 + vLift * 0.35;

  float reach = max(edge, 0.0);
  vec3 near = textureLod(tPicture, clamp(uv, 0.04, 0.96), 6.0).rgb;
  float falloff = exp(-reach * 13.0) * smoothstep(0.32, 0.12, reach);
  vec3 glow = mix(near, vec3(0.96, 0.5, 0.36), 0.65) * falloff * 0.17 * uHeight;

  vec3 shown = mix(glow, toScreen(picture), inside);
  color = vec4(shown, inside) * uVisible;
}
`;
