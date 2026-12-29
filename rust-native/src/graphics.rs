use crate::{
    content::RECIPES,
    game::{Menu, UiState},
    platform::SDL_GL_GetProcAddress,
    world::{World, CHUNK, COLORS, NAMES, X, Y, Z},
};
use std::{
    ffi::{c_char, c_void, CString},
    ptr,
};
macro_rules! api{($($n:ident:$t:ty),*$(,)?)=>{
 #[allow(non_snake_case)]pub struct Gl{$(pub $n:$t),*}
 impl Gl{pub unsafe fn load()->Result<Self,String>{Ok(Self{$($n:{let s=CString::new(concat!("gl",stringify!($n))).unwrap();let p=SDL_GL_GetProcAddress(s.as_ptr());if p.is_null(){return Err(format!("missing {}",s.to_string_lossy()))}std::mem::transmute::<*mut c_void,$t>(p)}),*})}}
}}
api! {
 ClearColor:unsafe extern "C" fn(f32,f32,f32,f32),Clear:unsafe extern "C" fn(u32),Viewport:unsafe extern "C" fn(i32,i32,i32,i32),Enable:unsafe extern "C" fn(u32),Disable:unsafe extern "C" fn(u32),
 CreateShader:unsafe extern "C" fn(u32)->u32,ShaderSource:unsafe extern "C" fn(u32,i32,*const *const c_char,*const i32),CompileShader:unsafe extern "C" fn(u32),GetShaderiv:unsafe extern "C" fn(u32,u32,*mut i32),GetShaderInfoLog:unsafe extern "C" fn(u32,i32,*mut i32,*mut c_char),DeleteShader:unsafe extern "C" fn(u32),
 CreateProgram:unsafe extern "C" fn()->u32,AttachShader:unsafe extern "C" fn(u32,u32),BindAttribLocation:unsafe extern "C" fn(u32,u32,*const c_char),LinkProgram:unsafe extern "C" fn(u32),GetProgramiv:unsafe extern "C" fn(u32,u32,*mut i32),GetProgramInfoLog:unsafe extern "C" fn(u32,i32,*mut i32,*mut c_char),UseProgram:unsafe extern "C" fn(u32),DeleteProgram:unsafe extern "C" fn(u32),
 GetUniformLocation:unsafe extern "C" fn(u32,*const c_char)->i32,UniformMatrix4fv:unsafe extern "C" fn(i32,i32,u8,*const f32),
 Uniform4fv:unsafe extern "C" fn(i32,i32,*const f32),
 Uniform1f:unsafe extern "C" fn(i32,f32),Uniform1i:unsafe extern "C" fn(i32,i32),GenTextures:unsafe extern "C" fn(i32,*mut u32),DeleteTextures:unsafe extern "C" fn(i32,*const u32),BindTexture:unsafe extern "C" fn(u32,u32),TexParameteri:unsafe extern "C" fn(u32,u32,i32),TexImage2D:unsafe extern "C" fn(u32,i32,i32,i32,i32,i32,u32,u32,*const c_void),ActiveTexture:unsafe extern "C" fn(u32),
 GenBuffers:unsafe extern "C" fn(i32,*mut u32),DeleteBuffers:unsafe extern "C" fn(i32,*const u32),BindBuffer:unsafe extern "C" fn(u32,u32),BufferData:unsafe extern "C" fn(u32,isize,*const c_void,u32),EnableVertexAttribArray:unsafe extern "C" fn(u32),VertexAttribPointer:unsafe extern "C" fn(u32,i32,u32,u8,i32,*const c_void),DrawArrays:unsafe extern "C" fn(u32,i32,i32),
 TexSubImage2D:unsafe extern "C" fn(u32,i32,i32,i32,i32,i32,u32,u32,*const c_void),
 DepthMask:unsafe extern "C" fn(u8),BlendFunc:unsafe extern "C" fn(u32,u32),
 ReadPixels:unsafe extern "C" fn(i32,i32,i32,i32,u32,u32,*mut c_void),PixelStorei:unsafe extern "C" fn(u32,i32),GetString:unsafe extern "C" fn(u32)->*const u8,GetError:unsafe extern "C" fn()->u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    p: [f32; 3],
    c: [f32; 3],
    uv: [f32; 2],
}
struct Mesh {
    ready: bool,
    vbo: u32,
    count: i32,
    water: i32,
}
pub struct Renderer {
    assets: Option<crate::assets::Pack>,
    asset_texture: u32,
    imported: Vec<Vertex>,
    water_frame: usize,
    pub gl: Gl,
    program: u32,
    mvp: i32,
    light: i32,
    point_lights: i32,
    local_light: i32,
    opacity: i32,
    uv_scale: i32,
    fog: i32,
    fog_eye: i32,
    submerged_since: Option<f32>,
    expansion_pixels: Option<Vec<u8>>,
    villager_variant: u8,
    texture: u32,
    chunks: Vec<Mesh>,
    dirty_meshes: Vec<bool>,
    pub frame_uploads: u64,
    pub total_uploads: u64,
    pub culled_chunks: usize,
    scratch: u32,
    pub width: i32,
    pub height: i32,
    ui: Vec<Vertex>,
    pub player_skin: crate::skin::Skin,
    pub drawn_chunks: usize,
    pub drawn_vertices: usize,
}
const FACES: [[[f32; 3]; 4]; 6] = [
    [[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]],
    [[0., 0., 1.], [0., 1., 1.], [0., 1., 0.], [0., 0., 0.]],
    [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]],
    [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
    [[1., 0., 1.], [1., 1., 1.], [0., 1., 1.], [0., 0., 1.]],
    [[0., 0., 0.], [0., 1., 0.], [1., 1., 0.], [1., 0., 0.]],
];
const NEIGHBORS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
const CUBE_FACE_INDICES: [[usize; 4]; 6] = [
    [1, 3, 7, 5],
    [4, 6, 2, 0],
    [6, 7, 3, 2],
    [0, 1, 5, 4],
    [5, 7, 6, 4],
    [0, 2, 3, 1],
];
const CUBE_FACE_SHADES: [f32; 6] = [0.82, 0.72, 1., 0.55, 0.88, 0.7];
#[derive(Clone, Copy)]
struct FrustumPlanes([[f32; 4]; 6]);
impl FrustumPlanes {
    #[inline]
    fn from_matrix(m: [f32; 16]) -> Self {
        let mut planes = [[0f32; 4]; 6];
        for (idx, (axis, sign)) in [(0, 1.), (0, -1.), (1, 1.), (1, -1.), (2, 1.), (2, -1.)]
            .into_iter()
            .enumerate()
        {
            planes[idx] = std::array::from_fn(|i| m[i * 4 + 3] + sign * m[i * 4 + axis]);
        }
        Self(planes)
    }
    #[inline]
    fn box_visible(&self, lo: [f32; 3], hi: [f32; 3]) -> bool {
        for p in &self.0 {
            let far = p[0] * if p[0] >= 0. { hi[0] } else { lo[0] }
                + p[1] * if p[1] >= 0. { hi[1] } else { lo[1] }
                + p[2] * if p[2] >= 0. { hi[2] } else { lo[2] }
                + p[3];
            if far < -0.01 {
                return false;
            }
        }
        true
    }
}
fn identity() -> [f32; 16] {
    [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ]
}
fn multiply(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut r = [0.; 16];
    for c in 0..4 {
        for y in 0..4 {
            for k in 0..4 {
                r[c * 4 + y] += a[k * 4 + y] * b[c * 4 + k]
            }
        }
    }
    r
}
fn matrix(p: [f32; 5], aspect: f32) -> [f32; 16] {
    let d = crate::world::direction(p[3], p[4]);
    let right = [p[3].cos(), 0., p[3].sin()];
    let up = [
        -p[3].sin() * p[4].sin(),
        p[4].cos(),
        p[3].cos() * p[4].sin(),
    ];
    let pos = [p[0], p[1] + 1.62, p[2]];
    let dot = |v: [f32; 3]| v[0] * pos[0] + v[1] * pos[1] + v[2] * pos[2];
    let view = [
        right[0],
        up[0],
        -d[0],
        0.,
        right[1],
        up[1],
        -d[1],
        0.,
        right[2],
        up[2],
        -d[2],
        0.,
        -dot(right),
        -dot(up),
        dot(d),
        1.,
    ];
    let f = 1. / (70f32.to_radians() / 2.).tan();
    let n = 0.08;
    let far = 140.;
    multiply(
        [
            f / aspect,
            0.,
            0.,
            0.,
            0.,
            f,
            0.,
            0.,
            0.,
            0.,
            (far + n) / (n - far),
            -1.,
            0.,
            0.,
            2. * far * n / (n - far),
            0.,
        ],
        view,
    )
}
impl Renderer {
    pub unsafe fn new(
        world: &World,
        width: i32,
        height: i32,
        pack_path: &std::path::Path,
    ) -> Result<Self, String> {
        let gl = Gl::load()?;
        for (label, name) in [
            ("GL_VENDOR", 0x1f00),
            ("GL_RENDERER", 0x1f01),
            ("GL_VERSION", 0x1f02),
        ] {
            let p = (gl.GetString)(name);
            if !p.is_null() {
                println!(
                    "{}={}",
                    label,
                    std::ffi::CStr::from_ptr(p as _).to_string_lossy()
                )
            }
        }
        let vs=shader(&gl,0x8b31,"attribute vec3 a_pos;attribute vec3 a_color;attribute vec2 a_uv;uniform mat4 u_mvp;uniform float u_light;uniform float u_local;uniform vec4 u_eye;uniform mediump vec4 u_fog;uniform vec4 u_lights[4];varying vec3 v_color;varying vec2 v_uv;varying float v_light;varying mediump float v_distance;void main(){v_color=a_color;v_uv=a_uv;float l=0.0;if(u_local>0.5){for(int i=0;i<4;i++){if(u_lights[i].w>0.0){vec3 d=a_pos-u_lights[i].xyz;l=max(l,max(0.0,1.0-dot(d,d)/(u_lights[i].w*u_lights[i].w))*1.15);}}}v_light=max(u_light,l);v_distance=0.0;if(u_fog.a>0.0){v_distance=length(a_pos-u_eye.xyz);}gl_Position=u_mvp*vec4(a_pos,1.0);}")?;
        let fs=shader(&gl,0x8b30,"precision mediump float;varying vec3 v_color;varying vec2 v_uv;varying float v_light;varying mediump float v_distance;uniform sampler2D u_atlas;uniform float u_opacity;uniform float u_vscale;uniform mediump vec4 u_fog;void main(){vec3 c=v_color;if(v_uv.x>=0.0){vec4 t=texture2D(u_atlas,vec2(v_uv.x,v_uv.y*u_vscale));if(t.a<0.5)discard;c*=t.rgb;}vec3 lit=c*v_light;if(u_fog.a>0.0){lit=mix(lit,u_fog.rgb,clamp(v_distance*u_fog.a,0.0,0.98));}gl_FragColor=vec4(lit,u_opacity);}")?;
        let program = (gl.CreateProgram)();
        (gl.AttachShader)(program, vs);
        (gl.AttachShader)(program, fs);
        (gl.BindAttribLocation)(program, 0, b"a_pos\0".as_ptr() as _);
        (gl.BindAttribLocation)(program, 1, b"a_color\0".as_ptr() as _);
        (gl.BindAttribLocation)(program, 2, b"a_uv\0".as_ptr() as _);
        (gl.LinkProgram)(program);
        (gl.DeleteShader)(vs);
        (gl.DeleteShader)(fs);
        let mut ok = 0;
        (gl.GetProgramiv)(program, 0x8b82, &mut ok);
        if ok == 0 {
            let mut b = [0u8; 2048];
            (gl.GetProgramInfoLog)(program, 2048, ptr::null_mut(), b.as_mut_ptr() as _);
            return Err(String::from_utf8_lossy(&b).into_owned());
        }
        let mvp = (gl.GetUniformLocation)(program, b"u_mvp\0".as_ptr() as _);
        let mut scratch = 0;
        (gl.GenBuffers)(1, &mut scratch);
        let light = (gl.GetUniformLocation)(program, b"u_light\0".as_ptr() as _);
        let point_lights = (gl.GetUniformLocation)(program, b"u_lights[0]\0".as_ptr() as _);
        let local_light = (gl.GetUniformLocation)(program, b"u_local\0".as_ptr() as _);
        let mut texture = 0;
        (gl.GenTextures)(1, &mut texture);
        (gl.ActiveTexture)(0x84c0);
        (gl.BindTexture)(0x0de1, texture);
        for name in [0x2800, 0x2801] {
            (gl.TexParameteri)(0x0de1, name, 0x2600)
        }
        for name in [0x2802, 0x2803] {
            (gl.TexParameteri)(0x0de1, name, 0x812f)
        }
        let mut pixels = atlas(&crate::skin::Skin::builtin(0));
        crate::realms::paint(&mut pixels);
        crate::gear::paint(&mut pixels);
        crate::village::paint(&mut pixels);
        crate::wilds::paint(&mut pixels);
        crate::homestead::paint(&mut pixels);
        crate::addons::paint(&mut pixels);
        crate::gates::paint(&mut pixels);
        crate::forge::paint(&mut pixels);
        crate::enchant::paint(&mut pixels);
        crate::redstone::paint(&mut pixels);
        crate::alchemy::paint(&mut pixels);
        crate::art_pack::paint(&mut pixels);
        crate::automation::paint(&mut pixels);
        crate::transport_env::paint(&mut pixels);
        crate::nether_combat::paint(&mut pixels);
        (gl.TexImage2D)(
            0x0de1,
            0,
            0x1908,
            256,
            512,
            0,
            0x1908,
            0x1401,
            pixels.as_ptr() as _,
        );
        (gl.UseProgram)(program);
        (gl.Uniform1i)(
            (gl.GetUniformLocation)(program, b"u_atlas\0".as_ptr() as _),
            0,
        );
        let opacity = (gl.GetUniformLocation)(program, b"u_opacity\0".as_ptr() as _);
        let uv_scale = (gl.GetUniformLocation)(program, b"u_vscale\0".as_ptr() as _);
        let fog = (gl.GetUniformLocation)(program, b"u_fog\0".as_ptr() as _);
        let fog_eye = (gl.GetUniformLocation)(program, b"u_eye\0".as_ptr() as _);
        if fog < 0 || fog_eye < 0 {
            return Err("water fog shader uniforms missing".into());
        }
        let mut r = Self {
            assets: None,
            asset_texture: 0,
            imported: Vec::with_capacity(18000),
            water_frame: usize::MAX,
            gl,
            program,
            mvp,
            light,
            point_lights,
            local_light,
            opacity,
            uv_scale,
            fog,
            fog_eye,
            submerged_since: None,
            expansion_pixels: None,
            villager_variant: 0,
            texture,
            chunks: Vec::new(),
            dirty_meshes: vec![false; ((X / 16) * (Z / 16)) as usize],
            frame_uploads: 0,
            total_uploads: 0,
            culled_chunks: 0,
            scratch,
            width,
            height,
            ui: Vec::with_capacity(24000),
            player_skin: crate::skin::Skin::builtin(0),
            drawn_chunks: 0,
            drawn_vertices: 0,
        };
        r.load_pack(pack_path).map_err(|e| e.to_string())?;
        for cz in 0..Z / CHUNK {
            for cx in 0..X / CHUNK {
                let mut vbo = 0;
                (r.gl.GenBuffers)(1, &mut vbo);
                r.chunks.push(Mesh {
                    ready: false,
                    vbo,
                    count: 0,
                    water: 0,
                });
                if (cx - world.player[0] as i32 / CHUNK).abs() <= 2
                    && (cz - world.player[2] as i32 / CHUNK).abs() <= 2
                {
                    r.rebuild(world, cx, cz);
                }
            }
        }
        println!(
            "MESH_READY chunks={} vertices={}",
            r.chunks.len(),
            r.chunks.iter().map(|m| m.count as usize).sum::<usize>()
        );
        Ok(r)
    }
    pub unsafe fn rebuild(&mut self, w: &World, cx: i32, cz: i32) {
        if cx < 0 || cz < 0 || cx >= X / CHUNK || cz >= Z / CHUNK {
            return;
        }

        let index = (cz * (X / CHUNK) + cx) as usize;
        self.dirty_meshes[index] = false;
        let distance =
            ((cx * 16 + 8) as f32 - w.player[0]).hypot((cz * 16 + 8) as f32 - w.player[2]);
        if distance > 108. {
            let m = &mut self.chunks[index];
            if m.ready {
                (self.gl.BindBuffer)(0x8892, m.vbo);
                (self.gl.BufferData)(0x8892, 0, ptr::null(), 0x88e4);
                m.ready = false;
                m.count = 0;
                m.water = 0;
            }
            return;
        }
        let mut vertices = Vec::with_capacity(16000);
        let mut water = Vec::new();
        for y in 0..Y {
            for z in cz * CHUNK..(cz + 1) * CHUNK {
                for x in cx * CHUNK..(cx + 1) * CHUNK {
                    let id = w.get(x, y, z);
                    if id == 0
                        || matches!(id, 18 | 26)
                        || matches!(id, 19 | 25 | 27 | 28) && w.object_at([x, y, z]).is_some()
                    {
                        continue;
                    }
                    let fluid = crate::water::is(id);

                    if matches!(id, 21 | 22 | 24 | 146) {
                        let tile = match id {
                            21 => 171,
                            22 => 172,
                            146 => 496,
                            _ => 173,
                        };
                        let tint = if id == 146 { [1.35; 3] } else { [0.92; 3] };
                        for quad in [
                            [
                                [0.146, 0., 0.146],
                                [0.146, 1., 0.146],
                                [0.854, 1., 0.854],
                                [0.854, 0., 0.854],
                            ],
                            [
                                [0.854, 0., 0.146],
                                [0.854, 1., 0.146],
                                [0.146, 1., 0.854],
                                [0.146, 0., 0.854],
                            ],
                        ] {
                            for k in [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] {
                                let q = quad[k];
                                let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                                vertices.push(Vertex {
                                    p: [x as f32 + q[0], y as f32 + q[1], z as f32 + q[2]],
                                    c: tint,
                                    uv: block_uv(tile, t),
                                });
                            }
                        }
                        continue;
                    }
                    let front = if id == 17 {
                        w.object_at([x, y, z])
                            .map(|i| w.objects[i].front_face())
                            .unwrap_or(4)
                    } else {
                        5
                    };
                    let fluid_shape = [([0.; 3], [1., crate::water::height(id), 1.])];
                    let corners = if fluid {
                        [
                            crate::water::corner(w, x, y, z, 0, 0),
                            crate::water::corner(w, x, y, z, 1, 0),
                            crate::water::corner(w, x, y, z, 0, 1),
                            crate::water::corner(w, x, y, z, 1, 1),
                        ]
                    } else {
                        [1.; 4]
                    };
                    let mut chest_shapes = crate::content::boxes(id).to_vec();
                    if id == 16 {
                        if let Some(i) = w.object_at([x, y, z]) {
                            for p in w.chest_keys(i) {
                                if p != [x, y, z] {
                                    for (lo, hi) in &mut chest_shapes {
                                        if p[0] > x {
                                            hi[0] = 1.;
                                        }
                                        if p[0] < x {
                                            lo[0] = 0.;
                                        }
                                        if p[2] > z {
                                            hi[2] = 1.;
                                        }
                                        if p[2] < z {
                                            lo[2] = 0.;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let shapes = if fluid {
                        &fluid_shape[..]
                    } else {
                        &chest_shapes[..]
                    };
                    for (lo, hi) in shapes {
                        for (face, n) in NEIGHBORS.iter().enumerate() {
                            let next = w.get(x + n[0], y + n[1], z + n[2]);
                            if id == 16 {
                                if let Some(i) = w.object_at([x, y, z]) {
                                    let keys = w.chest_keys(i);
                                    if keys.len() == 2
                                        && keys.contains(&[x + n[0], y + n[1], z + n[2]])
                                    {
                                        continue;
                                    }
                                }
                            }
                            if (id < 16 || id >= 62 && id != 66 || fluid)
                                && (crate::content::opaque(next)
                                    || crate::foliage::leaf(id) && crate::foliage::leaf(next)
                                    || fluid && crate::water::is(next))
                            {
                                continue;
                            }
                            let shade = [0.82, 0.72, 1., 0.52, 0.86, 0.66][face]
                                * if matches!(id, 20 | 75 | 76) { 1.8 } else { 1. };
                            let tile = match (id, face) {
                                (62, _) => 6,
                                (63..=66, _) => crate::frontier::tile(id, face),
                                (1, 2) => 1,
                                (1, 3) => 2,
                                (1, _) => 0,
                                (5, 2) | (5, 3) => 14,
                                (9, 2) => 15,
                                (17, _) if face != front => 3,
                                (44, _) => {
                                    if self.assets.is_some() {
                                        44
                                    } else {
                                        13
                                    }
                                }
                                (45 | 46, _) => 8,
                                (60, 2)
                                    if w.life
                                        .soils
                                        .iter()
                                        .any(|s| s.p == [x, y, z] && s.moisture > 0) =>
                                {
                                    170
                                }
                                (61, _) => 0,
                                (47..=60, _) => {
                                    crate::expansion::block_tile(id, face).unwrap() as u8
                                }
                                _ => {
                                    if fluid {
                                        if id == 23 {
                                            23
                                        } else {
                                            31
                                        }
                                    } else {
                                        id
                                    }
                                }
                            };
                            for k in [0, 1, 2, 0, 2, 3] {
                                let q = FACES[face][k];
                                let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                                let uv = block_uv(
                                    if id == 61 {
                                        crate::farming::texture(w, [x, y, z])
                                    } else if id == 154 {
                                        505
                                    } else if id == 153 {
                                        if face == 2 { 504 } else { 503 }
                                    } else if id == 152 {
                                        502
                                    } else if (147..=151).contains(&id) {
                                        497 + id as usize - 147
                                    } else if id == 145 {
                                        if face == 2 { 474 } else { 475 }
                                    } else if id == 144 {
                                        if face == 2 { 473 } else { 472 }
                                    } else if id == 143 {
                                        471
                                    } else if matches!(id, 141 | 142) {
                                        if face == 2 { 469 } else if face == 3 { 470 } else { 467 }
                                    } else if matches!(id, 139 | 140) {
                                        if face == 2 { 468 } else if face == 3 { 470 } else { 467 }
                                    } else if matches!(id, 137 | 138) {
                                        466
                                    } else if id == 136 {
                                        465
                                    } else if id == 135 {
                                        464
                                    } else if id == 134 {
                                        427
                                    } else if id == 133 {
                                        426
                                    } else if id == 44 && self.assets.is_none() {
                                        459
                                    } else if id == 132 {
                                        if face == 2 || face == 3 { 425 } else { 424 }
                                    } else if (124..=131).contains(&id) {
                                        416 + id as usize - 124
                                    } else if id == 123 {
                                        if face == 2 { 395 } else { 394 }
                                    } else if id == 122 {
                                        if face == 2 { 393 } else { 392 }
                                    } else if (115..=121).contains(&id) {
                                        if (119..=120).contains(&id) && face != 2 {
                                            391
                                        } else {
                                            384 + id as usize - 115
                                        }
                                    } else if (111..=114).contains(&id) {
                                        368 + id as usize - 111
                                    } else if (105..=110).contains(&id) {
                                        334 + id as usize - 105
                                    } else if matches!(id, 95..=104) {
                                        310 + id as usize - 95
                                    } else if (79..=94).contains(&id) {
                                        288 + id as usize - 79
                                    } else if (67..=78).contains(&id) {
                                        256 + id as usize - 67
                                    } else {
                                        tile as usize
                                    },
                                    t,
                                );
                                let vertex = Vertex {
                                    p: [
                                        x as f32 + lo[0] + q[0] * (hi[0] - lo[0]),
                                        y as f32
                                            + if fluid {
                                                q[1] * corners
                                                    [(q[0] as usize) + 2 * (q[2] as usize)]
                                            } else {
                                                lo[1] + q[1] * (hi[1] - lo[1])
                                            },
                                        z as f32 + lo[2] + q[2] * (hi[2] - lo[2]),
                                    ],
                                    c: [shade; 3],
                                    uv,
                                };
                                if fluid {
                                    water.push(vertex)
                                } else {
                                    vertices.push(vertex)
                                }
                            }
                        }
                    }
                    if id == 46 {
                        for face in [0, 1, 2, 4, 5] {
                            let n = NEIGHBORS[face];
                            let next = w.get(x + n[0], y + n[1], z + n[2]);
                            if crate::content::opaque(next) || crate::water::is(next) || next == 46
                            {
                                continue;
                            }
                            for k in [0, 1, 2, 0, 2, 3] {
                                let q = FACES[face][k];
                                let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                                water.push(Vertex {
                                    p: [
                                        x as f32 + q[0],
                                        y as f32 + 0.5 + q[1] * (8. / 9. - 0.5),
                                        z as f32 + q[2],
                                    ],
                                    c: [[0.82, 0.72, 1., 0.52, 0.86, 0.66][face]; 3],
                                    uv: block_uv(23, t),
                                });
                            }
                        }
                    }
                }
            }
        }
        for o in &w.objects {
            if o.kind == 18
                && o.cells()
                    .iter()
                    .any(|(p, _)| p[0] / 16 == cx && p[2] / 16 == cz)
            {
                vertices.extend(bed_geometry(o, cx, cz, self.assets.is_some()));
            }
        }

        let wanted = (vertices.len() + water.len()) * 32;
        let mut other: Vec<_> = (0..self.chunks.len())
            .filter(|i| *i != index && self.chunks[*i].ready)
            .collect();
        let dist = |i: usize| {
            let x = (i as i32 % (X / 16)) * 16 + 8;
            let z = (i as i32 / (X / 16)) * 16 + 8;
            (x as f32 - w.player[0]).powi(2) + (z as f32 - w.player[2]).powi(2)
        };
        other.sort_by(|a, b| dist(*b).total_cmp(&dist(*a)));
        let mut bytes: usize = other
            .iter()
            .map(|i| (self.chunks[*i].count + self.chunks[*i].water) as usize * 32)
            .sum();
        let mut count = other.len();
        for i in other {
            if bytes + wanted > 64 * 1024 * 1024 || count + 1 > 121 {
                let m = &mut self.chunks[i];
                bytes -= (m.count + m.water) as usize * 32;
                count -= 1;
                (self.gl.BindBuffer)(0x8892, m.vbo);
                (self.gl.BufferData)(0x8892, 0, ptr::null(), 0x88e4);
                m.ready = false;
                m.count = 0;
                m.water = 0;
            }
        }
        assert!(
            bytes + wanted <= 64 * 1024 * 1024 && count + 1 <= 121,
            "mesh upload exceeded bounded cache"
        );
        let m = &mut self.chunks[(cz * (X / CHUNK) + cx) as usize];
        self.frame_uploads += 1;
        self.total_uploads += 1;
        m.ready = true;
        m.count = vertices.len() as i32;
        m.water = water.len() as i32;
        vertices.extend(water);
        (self.gl.BindBuffer)(0x8892, m.vbo);
        (self.gl.BufferData)(
            0x8892,
            (vertices.len() * 32) as isize,
            vertices.as_ptr() as _,
            0x88e4,
        );
    }
    pub fn invalidate(&mut self, cx: i32, cz: i32) {
        if cx >= 0 && cz >= 0 && cx < X / 16 && cz < Z / 16 {
            self.dirty_meshes[(cz * (X / 16) + cx) as usize] = true;
        }
    }
    pub unsafe fn edited(&mut self, _w: &World, x: i32, z: i32) {
        let cx = x / CHUNK;
        let cz = z / CHUNK;
        self.invalidate(cx, cz);
        if x % CHUNK == 0 {
            self.invalidate(cx - 1, cz);
        }
        if x % CHUNK == CHUNK - 1 {
            self.invalidate(cx + 1, cz);
        }
        if z % CHUNK == 0 {
            self.invalidate(cx, cz - 1);
        }
        if z % CHUNK == CHUNK - 1 {
            self.invalidate(cx, cz + 1);
        }
    }
    pub fn pending_meshes(&self) -> usize {
        self.dirty_meshes.iter().filter(|v| **v).count()
    }
    pub fn cache_stats(&self) -> (usize, usize) {
        (
            self.chunks.iter().filter(|m| m.ready).count(),
            self.chunks
                .iter()
                .map(|m| (m.count + m.water) as usize * 32)
                .sum(),
        )
    }
    unsafe fn attribs(&self) {
        (self.gl.EnableVertexAttribArray)(0);
        (self.gl.EnableVertexAttribArray)(1);
        (self.gl.EnableVertexAttribArray)(2);
        (self.gl.VertexAttribPointer)(0, 3, 0x1406, 0, 32, ptr::null());
        (self.gl.VertexAttribPointer)(1, 3, 0x1406, 0, 32, 12usize as _);
        (self.gl.VertexAttribPointer)(2, 2, 0x1406, 0, 32, 24usize as _)
    }
    pub unsafe fn draw(&mut self, w: &World, ui: &UiState) {
        let daylight = 0.45
            + 0.55
                * ((w.game_time - 150.) * std::f32::consts::TAU / 600.)
                    .cos()
                    .mul_add(0.5, 0.5);
        let climate = crate::realms::weather(w, ui.settings);
        let dimension = crate::gates::kind(w.seed);
        let realm = crate::realms::realm(w);
        let daylight = (if dimension > 0 {
            0.96
        } else if realm == 1 {
            0.88
        } else {
            daylight
        }) * [1., 0.85, 0.74][climate as usize];
        let daylight = daylight
            * w.sleep
                .as_ref()
                .map(|s| 1. - ((s.elapsed - 3.) / 2.).clamp(0., 0.95))
                .unwrap_or(1.);

        let viewpoint = w.camera_pose(ui.settings.camera_mode());
        let view_projection = matrix(viewpoint, self.width as f32 / self.height as f32);
        let frustum = crate::render_policy::Frustum(view_projection);
        let planes = FrustumPlanes::from_matrix(view_projection);
        self.frame_uploads = 0;
        self.culled_chunks = 0;
        (self.gl.Viewport)(0, 0, self.width, self.height);
        let was_submerged = self.submerged_since.is_some();
        let submerged = w.water_at([viewpoint[0], viewpoint[1] + 1.62, viewpoint[2]]);
        let fog = if submerged {
            let entered = *self.submerged_since.get_or_insert(w.game_time);
            let t = (w.game_time - entered).max(0.);
            let fraction = if t < 5. {
                0.25 + 0.35 * t / 5.
            } else {
                (0.6 + 0.4 * (t - 5.) / 25.).min(1.)
            };
            [
                68. / 255. * daylight,
                175. / 255. * daylight,
                245. / 255. * daylight,
                1. / (0.01 + (60. - 0.01) * fraction),
            ]
        } else {
            self.submerged_since = None;
            match dimension {
                1 => [0.48, 0.105, 0.04, 1. / 46.],
                2 => [0.10, 0.05, 0.19, 1. / 66.],
                3 => [0.06, 0.42, 0.43, 1. / 48.],
                _ => [0.; 4],
            }
        };
        if submerged != was_submerged {
            println!(
                "WATER_VIEW underwater={} fog_end={}",
                submerged,
                if fog[3] > 0. { 1. / fog[3] } else { 0. }
            );
        }
        if submerged || dimension > 0 {
            (self.gl.ClearColor)(fog[0], fog[1], fog[2], 1.);
        } else {
            (self.gl.ClearColor)(0.46 * daylight, 0.71 * daylight, 0.91 * daylight, 1.);
        }

        (self.gl.Clear)(0x4000 | 0x100);
        (self.gl.Enable)(0x0b71);
        (self.gl.Enable)(0x0b44);
        (self.gl.UseProgram)(self.program);
        if !submerged && dimension == 0 {
            self.skies(w, viewpoint, climate, daylight);
        }
        let eye = [viewpoint[0], viewpoint[1] + 1.62, viewpoint[2], 0.];
        (self.gl.Uniform4fv)(self.fog_eye, 1, eye.as_ptr());
        (self.gl.Uniform4fv)(self.fog, 1, fog.as_ptr());
        (self.gl.Uniform1f)(self.light, daylight);
        let lamps = self.light_sources(w);
        (self.gl.Uniform4fv)(self.point_lights, 4, lamps.as_ptr() as _);
        (self.gl.Uniform1f)(
            self.local_light,
            if lamps.iter().any(|p| p[3] > 0.) {
                1.
            } else {
                0.
            },
        );
        (self.gl.Uniform1f)(self.opacity, 1.);
        (self.gl.ActiveTexture)(0x84c0);
        (self.gl.BindTexture)(0x0de1, self.texture);
        (self.gl.Uniform1f)(self.uv_scale, 0.25);
        self.animate_water(w.game_time);
        (self.gl.UniformMatrix4fv)(self.mvp, 1, 0, view_projection.as_ptr());

        // Stream nearest meshes, bounded GPU cache independent of world area.
        let radius = ui.settings.view.min(5) as f32 * 16. + 12.;
        let distance = |i: usize| {
            let x = (i as i32 % (X / 16)) * 16 + 8;
            let z = (i as i32 / (X / 16)) * 16 + 8;
            (x as f32 - w.player[0]).powi(2) + (z as f32 - w.player[2]).powi(2)
        };
        let mut needed: Vec<usize> = (0..self.chunks.len())
            .filter(|i| {
                distance(*i) <= radius * radius
                    && frustum.chunk(*i as i32 % (X / 16), *i as i32 / (X / 16))
            })
            .collect();
        needed.sort_by(|a, b| distance(*a).total_cmp(&distance(*b)));
        let missing: Vec<_> = needed
            .iter()
            .copied()
            .filter(|i| !self.chunks[*i].ready || self.dirty_meshes[*i])
            .take(2)
            .collect();
        for i in missing {
            self.rebuild(w, i as i32 % (X / 16), i as i32 / (X / 16));
        }
        let mut cached: Vec<_> = (0..self.chunks.len())
            .filter(|i| self.chunks[*i].ready)
            .collect();
        cached.sort_by(|a, b| distance(*b).total_cmp(&distance(*a)));
        let mut bytes: usize = cached
            .iter()
            .map(|i| (self.chunks[*i].count + self.chunks[*i].water) as usize * 32)
            .sum();
        let mut count = cached.len();
        for i in cached {
            if distance(i) > (radius + 16.).powi(2) || bytes > 64 * 1024 * 1024 || count > 121 {
                let m = &mut self.chunks[i];
                bytes -= (m.count + m.water) as usize * 32;
                count -= 1;
                (self.gl.BindBuffer)(0x8892, m.vbo);
                (self.gl.BufferData)(0x8892, 0, ptr::null(), 0x88e4);
                m.ready = false;
                m.count = 0;
                m.water = 0;
            }
        }
        self.drawn_chunks = 0;
        self.drawn_vertices = 0;
        for (i, m) in self.chunks.iter().enumerate() {
            if !m.ready {
                continue;
            }
            let cx = (i as i32 % (X / CHUNK)) * CHUNK + CHUNK / 2;
            let cz = (i as i32 / (X / CHUNK)) * CHUNK + CHUNK / 2;
            let radius = ui.settings.view.min(5) as f32 * CHUNK as f32 + 12.;
            if (cx as f32 - w.player[0]).powi(2) + (cz as f32 - w.player[2]).powi(2)
                > radius * radius
            {
                continue;
            }
            if !frustum.chunk(i as i32 % (X / 16), i as i32 / (X / 16)) {
                self.culled_chunks += 1;
                continue;
            }
            self.drawn_chunks += 1;
            self.drawn_vertices += m.count as usize;
            (self.gl.BindBuffer)(0x8892, m.vbo);
            self.attribs();
            (self.gl.DrawArrays)(0x0004, 0, m.count)
        }
        let mut order: Vec<_> = (0..self.chunks.len())
            .filter(|i| self.chunks[*i].water > 0)
            .collect();
        order.sort_by(|a, b| {
            let dist = |i: usize| {
                let x = (i as i32 % (X / CHUNK)) * 16 + 8;
                let z = (i as i32 / (X / CHUNK)) * 16 + 8;
                (x as f32 - w.player[0]).powi(2) + (z as f32 - w.player[2]).powi(2)
            };
            dist(*b).total_cmp(&dist(*a))
        });
        (self.gl.Enable)(0x0be2);
        (self.gl.BlendFunc)(0x0302, 0x0303);
        (self.gl.DepthMask)(0);
        // Water is visible from either side, including a submerged camera.
        (self.gl.Disable)(0x0b44);
        (self.gl.Uniform1f)(self.opacity, 0.58);
        for i in order {
            let x = (i as i32 % (X / CHUNK)) * 16 + 8;
            let z = (i as i32 / (X / CHUNK)) * 16 + 8;
            let radius = ui.settings.view as f32 * 16. + 12.;
            if (x as f32 - w.player[0]).powi(2) + (z as f32 - w.player[2]).powi(2) > radius * radius
            {
                continue;
            }
            if !frustum.chunk(i as i32 % (X / 16), i as i32 / (X / 16)) {
                continue;
            }
            let m = &self.chunks[i];
            (self.gl.BindBuffer)(0x8892, m.vbo);
            self.attribs();
            (self.gl.DrawArrays)(4, m.count, m.water);
        }
        (self.gl.Enable)(0x0b44);
        (self.gl.DepthMask)(1);
        (self.gl.Disable)(0x0be2);
        (self.gl.Uniform1f)(self.opacity, 1.);
        self.ui.clear();
        for o in &w.objects {
            if o.kind == 17 && o.input_n > 0 && (o.flags > 0 || o.fuel > 0) {
                for k in [0, 1, 2, 0, 2, 3] {
                    let face = o.front_face();
                    let p = FACES[face][k];
                    let offset = NEIGHBORS[face];
                    let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                    self.ui.push(Vertex {
                        p: [
                            o.p[0] as f32 + p[0] + offset[0] as f32 * 0.002,
                            o.p[1] as f32 + p[1],
                            o.p[2] as f32 + p[2] + offset[2] as f32 * 0.002,
                        ],
                        c: [1.1; 3],
                        uv: if self.assets.is_some() {
                            [(208.5 + t[0] * 15.) / 256., (112.5 + t[1] * 15.) / 128.]
                        } else {
                            [-1., -1.]
                        },
                    });
                }
            }
        }
        if crate::gates::kind(w.seed) == 2 {
            self.emberwing(&w.wing);
        }
        let actor_limit = (ui.settings.view as f32 * 16. + 8.).min(48.).powi(2);
        // Reuse the actor draw buffer. No chunk uploads and no allocation per door.
        for o in w.objects.iter().filter(|o| o.kind == 19) {
            let d = (o.p[0] as f32 - w.player[0]).powi(2) + (o.p[2] as f32 - w.player[2]).powi(2);
            if d <= (ui.settings.view as f32 * 16. + 12.).powi(2)
                && frustum.chunk(o.p[0] / 16, o.p[2] / 16)
            {
                door_geometry(o, &mut self.ui);
            }
        }
        for (i, actor) in w.actors.iter().enumerate() {
            if actor.health == 0
                || (actor.pos[0] - w.player[0]).powi(2) + (actor.pos[2] - w.player[2]).powi(2)
                    > actor_limit
            {
                continue;
            }
            let hit = if w.combat.fuse[i] > 0. && (w.combat.fuse[i] * 12.) as i32 % 2 == 0 {
                0.25
            } else {
                ui.hit
                    .filter(|(idx, _)| *idx == i)
                    .map(|(_, t)| t)
                    .unwrap_or(0.)
            };
            self.villager_variant = if w.economy.enabled {
                w.economy.traders[i].profession
            } else {
                0
            };
            if actor.health > 0 {
                let base = self.ui.len();
                let textured = self.imported.len();
                self.actor_body(
                    actor,
                    w.player,
                    hit,
                    if w.economy.enabled {
                        Some(w.routes[i].head)
                    } else {
                        None
                    },
                );
                if actor.kind == 4 && w.tags[i] == "jeb_" && hit <= 0. {
                    // Colour complete coat cuboids, leaving the muzzle and exposed legs unchanged.
                    let wool = crate::hatch::wool(w.game_time);
                    for v in self.ui[base..].iter_mut().take(36) {
                        for c in 0..3 {
                            v.c[c] *= wool[c]
                        }
                    }
                    // BRKREF01 sheep consists of six skin / fleece pairs.
                    // Select the outer cuboid before rotation, never classify by world axes.
                    if self.imported.len() - textured == 432 {
                        for pair in self.imported[textured..].chunks_exact_mut(72) {
                            let cube = &mut pair[36..];
                            for v in cube {
                                for c in 0..3 {
                                    v.c[c] *= wool[c]
                                }
                            }
                        }
                    }
                }
                if actor.young > 0 {
                    for v in self.ui[base..]
                        .iter_mut()
                        .chain(&mut self.imported[textured..])
                    {
                        for j in 0..3 {
                            v.p[j] = actor.pos[j] + (v.p[j] - actor.pos[j]) * actor.scale();
                        }
                    }
                }
            } else if hit > 0. {
                for n in 0..6 {
                    let angle = n as f32 * 1.047;
                    let spread = (0.28 - hit) * 4.;
                    self.actor_cube(
                        [
                            actor.pos[0] + angle.cos() * spread,
                            actor.pos[1] + 0.6 + spread * 0.3,
                            actor.pos[2] + angle.sin() * spread,
                        ],
                        [0.12; 3],
                        [0.9, 0.72, 0.28],
                        0.,
                    );
                }
            }
        }
        for (p, born) in &w.leaf_fx {
            let age = (w.game_time - *born).rem_euclid(600.);
            if age > 2.5 {
                continue;
            }
            let spread = age * 0.25;
            let py = p[1] + 0.2 - age * 0.7;
            let pad = spread + 0.06;
            if !planes.box_visible(
                [p[0] - pad, py - 0.04, p[2] - pad],
                [p[0] + pad, py + 0.04, p[2] + pad],
            ) {
                continue;
            }
            for n in 0..6 {
                let phase = n as f32 * 1.047 + age * 2.;
                let (sn, cs) = phase.sin_cos();
                self.actor_cube_sc(
                    [p[0] + sn * spread, py, p[2] + cs * spread],
                    [0.07, 0.012, 0.07],
                    [0.24, 0.48, 0.12],
                    cs,
                    sn,
                );
            }
        }
        if w.life.enabled {
            let mut items: Vec<_> = w
                .life
                .drops
                .iter()
                .filter(|d| {
                    (d.pos[0] - w.player[0]).hypot(d.pos[2] - w.player[2])
                        < (ui.settings.view * 16) as f32
                })
                .collect();
            items.sort_by(|a, b| {
                let dist =
                    |p: [f32; 3]| (p[0] - w.player[0]).powi(2) + (p[2] - w.player[2]).powi(2);
                dist(a.pos).total_cmp(&dist(b.pos))
            });
            for d in items.into_iter().take(32) {
                let pos = [
                    d.pos[0],
                    d.pos[1] + 0.17 + (d.age as f32 / 20. * 3. + d.serial as f32).sin() * 0.04,
                    d.pos[2],
                ];
                self.held_geometry(d.stack.id, pos, d.age as f32 / 20. * 1.4, 0.18);
            }
        }
        if w.sleep.is_none() && ui.settings.third_person && ui.emote.is_none() {
            self.worn_model(w, ui.player_walk);
        }
        for a in &w.gear.shots {
            self.actor_cube(
                a.pos,
                [0.04, 0.04, 0.61],
                [0.9, 0.69, 0.3],
                a.v[0].atan2(a.v[2]),
            );
        }
        for a in &w.combat.arrows {
            self.actor_cube(
                a.pos,
                [0.035, 0.035, 0.55],
                [0.68, 0.48, 0.23],
                a.velocity[0].atan2(a.velocity[2]),
            );
        }
        if let Some(s) = w.sleep.as_ref().filter(|_| ui.settings.camera_mode() > 0) {
            if self.assets.is_none() {
                let start = self.ui.len();
                self.local_avatar((10, 0.), [0.; 3], 0., 0., 0, 0.);
                let o = s.origin();
                let d = crate::lifestyle::bed_direction(s.facing);
                for v in &mut self.ui[start..] {
                    let [x, y, z] = v.p;
                    v.p = [
                        o[0] + x * d[1] as f32 + (y - 0.9) * d[0] as f32,
                        o[1] - z,
                        o[2] - x * d[0] as f32 + (y - 0.9) * d[1] as f32,
                    ];
                }
            }
            self.asset_model(
                if self.player_skin.slim { 1 } else { 0 },
                s.origin(),
                crate::lifestyle::bed_yaw(s.facing),
                0.,
                0.,
                Some((5, s.elapsed)),
                0.,
            );
        }
        if w.sleep.is_none() && ui.settings.third_person && self.assets.is_none() {
            let pos = [w.player[0], w.player[1], w.player[2]];
            self.local_avatar(
                ui.emote.unwrap_or((10, 0.)),
                pos,
                -w.player[3],
                ui.player_walk,
                ui.held,
                ui.swing,
            );
        }
        if w.sleep.is_none() && ui.settings.third_person && self.assets.is_some() {
            let yaw = -w.player[3];
            let emote = ui.emote.or(if ui.held != 0 || ui.swing > 0. {
                Some((if ui.held != 0 { 6 } else { 9 }, ui.swing))
            } else {
                None
            });
            let anchor = self.asset_model(
                if self.player_skin.slim { 1 } else { 0 },
                [w.player[0], w.player[1], w.player[2]],
                yaw,
                ui.player_walk,
                0.,
                emote,
                0.,
            );
            if let Some((hand, basis)) = anchor {
                let mesh_start = self.ui.len();
                let sprite = item_sprite(ui.held).is_some();
                let size = if sprite { 0.54 } else { 0.30 };
                let x = if sprite { -0.22 * size } else { 0. };
                let y = if sprite { 0.35 * size } else { 0.08 };
                self.held_geometry(
                    ui.held,
                    [
                        hand[0] + x * yaw.cos(),
                        hand[1] + y,
                        hand[2] - x * yaw.sin(),
                    ],
                    yaw,
                    0.30,
                );
                for v in &mut self.ui[mesh_start..] {
                    v.p = crate::hand_animation::rotate(v.p, hand, yaw, basis, true);
                }
            }
        }
        self.draw_world_animations(w, &planes);
        (self.gl.BindBuffer)(0x8892, self.scratch);
        (self.gl.BufferData)(
            0x8892,
            (self.ui.len() * 32) as isize,
            self.ui.as_ptr() as _,
            0x88e0,
        );
        self.attribs();
        (self.gl.DrawArrays)(4, 0, self.ui.len() as i32);
        self.ui.clear();
        self.flush_imported();
        if climate != 0 && !submerged {
            self.draw_rain(w, viewpoint, climate);
        }
        // Viewmodel and HUD use their own coordinates; do not apply world-distance fog.
        (self.gl.Uniform4fv)(self.fog, 1, [0f32; 4].as_ptr());
        if w.sleep.is_none()
            && ((ui.menu == Menu::None && !ui.settings.third_person) || ui.menu == Menu::Emotes)
        {
            // Isolate viewmodel depth from terrain, but retain self-occlusion:
            // disabling depth flattened the rig as rear faces painted over it.
            let eye = [w.player[0], w.player[1] + 1.3, w.player[2]];
            let mut handlight = daylight;
            for lamp in lamps {
                if lamp[3] > 0. {
                    let d = (eye[0] - lamp[0]).powi(2)
                        + (eye[1] - lamp[1]).powi(2)
                        + (eye[2] - lamp[2]).powi(2);
                    handlight = handlight.max((1. - d / (lamp[3] * lamp[3])).max(0.) * 1.15);
                }
            }
            (self.gl.Uniform1f)(self.light, handlight);
            (self.gl.Uniform1f)(self.local_light, 0.);
            (self.gl.Clear)(0x100);
            (self.gl.Enable)(0x0b71);
            let camera = if ui.menu == Menu::Emotes || ui.emote.is_some() {
                [0., 0., 0., 0., 0.]
            } else {
                [0., 0., 0., 0., 0.]
            };
            (self.gl.UniformMatrix4fv)(
                self.mvp,
                1,
                0,
                matrix(camera, self.width as f32 / self.height as f32).as_ptr(),
            );
            if ui.menu == Menu::Emotes || ui.emote.is_some() {
                self.avatar_preview(ui.emote.unwrap_or((ui.cursor as u8, 2.)));
            } else {
                if ui.held == 154 {
                    self.bow_view(w.gear.charge)
                } else {
                    self.firstperson_arm(
                        ui.swing,
                        ui.held,
                        ui.player_walk,
                        w.game_time,
                        crate::enchant::active_enchant(w).is_some(),
                    );
                }
                if w.gear.worn[4].count > 0 && ui.held != 154 {
                    self.guard_view(w.gear.guard);
                }
            }
            (self.gl.BindBuffer)(0x8892, self.scratch);
            (self.gl.BufferData)(
                0x8892,
                (self.ui.len() * 32) as isize,
                self.ui.as_ptr() as _,
                0x88e0,
            );
            self.attribs();
            (self.gl.DrawArrays)(4, 0, self.ui.len() as i32);
            self.ui.clear();
            self.flush_imported();
            (self.gl.Disable)(0x0b71);
        }
        self.rect(5., 5., 310., 22., [0.07, 0.10, 0.14]);
        self.text(
            10.,
            10.,
            &format!(
                "BRICKRUST 0.44 W{} {} FPS {}",
                ui.slot % 3 + 1,
                if w.creative { "CREATIVE" } else { "SURVIVAL" },
                ui.fps
            ),
            [1., 1., 1.],
            1.3,
        );
        self.rect(319., 5., 188., 22., [0.07, 0.10, 0.14]);
        self.text(
            326.,
            11.,
            &format!(
                "{}  {}",
                if (24..27).contains(&ui.slot) {
                    crate::crossroads::region(w.player[0] as i32, w.player[2] as i32)
                } else {
                    crate::realms::NAMES[(ui.slot / 3) as usize]
                },
                crate::realms::conditions(w, climate)
            ),
            [0.89, 0.94, 1.],
            1.25,
        );
        if ui.menu == Menu::None {
            if (24..27).contains(&ui.slot) && w.bag.enabled && w.bag.active().id == 176 {
                self.rect(341., 58., 165., 147., [0.065, 0.12, 0.15]);
                self.text(350., 65., "N   CROSSROADS", [1., 0.87, 0.48], 1.3);
                let p = |x: f32, z: f32| [347. + x * 0.30, 80. + z * 0.23];
                for (x, z, x2, z2) in [
                    (96., 96., 96., 304.),
                    (96., 208., 432., 208.),
                    (432., 96., 432., 432.),
                    (96., 432., 432., 432.),
                    (288., 350., 288., 432.),
                    (96., 304., 96., 432.),
                    (96., 304., 288., 304.),
                    (288., 176., 288., 350.),
                    (96., 96., 199., 96.),
                ] {
                    let [a, b] = p(x, z);
                    self.rect(
                        a,
                        b,
                        (x2 - x) * 0.30 + 2.,
                        (z2 - z) * 0.23 + 2.,
                        [0.67, 0.58, 0.4],
                    );
                }
                for (x, z, label) in [
                    (96., 96., "RIVER"),
                    (192., 96., "CAVE"),
                    (96., 208., "VALE"),
                    (192., 208., "HUB"),
                    (288., 176., "FARM"),
                    (96., 304., "MESA"),
                    (288., 304., "COAST"),
                    (432., 96., "MIST"),
                    (432., 208., "PASS"),
                    (432., 432., "BAY"),
                    (288., 432., "ISLES"),
                    (96., 432., "HILL"),
                ] {
                    let [a, b] = p(x, z);
                    self.rect(a - 2., b - 2., 6., 6., [0.54, 0.94, 0.69]);
                    self.text(a - 12., b - 12., label, [0.85, 1., 0.9], 0.97);
                }
                if let Some(k) = ui.route {
                    let (name, tx, tz) = crate::highlands::STOPS[k];
                    let [a, b] = p(tx as f32, tz as f32);
                    self.rect(a - 4., b - 4., 10., 10., [1., 0.68, 0.14]);
                    let d = crate::highlands::dist(w, k);
                    self.rect(341., 205., 165., 19., [0.08, 0.11, 0.15]);
                    self.text(
                        347.,
                        209.,
                        &format!("{}  {:.0} M", name, d),
                        [1., 0.83, 0.36],
                        1.05,
                    );
                }
                let [a, b] = p(w.player[0], w.player[2]);
                self.rect(a - 3., b - 3., 7., 7., [1., 0.32, 0.19]);
                self.rect(
                    a - 1. + 5. * w.player[3].sin(),
                    b - 1. - 5. * w.player[3].cos(),
                    3.,
                    3.,
                    [1., 0.86, 0.53],
                );
            }
            if w.bag.enabled && w.bag.active().id == 191 && w.bag.active().count > 0 {
                let info = if (18..21).contains(&ui.slot) || (24..27).contains(&ui.slot) {
                    let (x, z) = crate::wilds::bearing(w);
                    format!("CAVE   X {:+}   Z {:+}", x, z)
                } else {
                    "LENS   VISIT RIVER WILDS".into()
                };
                self.rect(144., 89., 224., 19., [0.06, 0.13, 0.17]);
                self.text(154., 94., &info, [0.53, 0.96, 0.91], 1.27);
            }
            if w.gear.flash > 0. || w.gear.parry > 0. {
                let col = if w.gear.flash > 0. {
                    [0.98, 0.24, 0.14]
                } else {
                    [0.35, 0.9, 1.]
                };
                self.rect(0., 0., 5., 384., col);
                self.rect(507., 0., 5., 384., col);
                self.rect(5., 0., 502., 4., col);
                self.rect(5., 380., 502., 4., col);
            }
            if w.nether.totem_flash > 0. {
                let col = [1.0, 0.84, 0.22];
                self.rect(0., 0., 7., 384., col);
                self.rect(505., 0., 7., 384., col);
                self.rect(7., 0., 498., 6., col);
                self.rect(7., 378., 498., 6., col);
                self.rect(164., 246., 184., 18., [0.22, 0.16, 0.04]);
                self.text(174., 250., "TOTEM SAVED YOU", [1.0, 0.92, 0.36], 1.15);
            }
            if ui.held == crate::nether_combat::ITEM_CROSSBOW {
                self.rect(172., 219., 168., 18., [0.06, 0.09, 0.14]);
                self.text(
                    180.,
                    223.,
                    if w.nether.crossbow_loaded {
                        "CROSSBOW LOADED - B FIRE"
                    } else {
                        "CROSSBOW - B LOAD ARROW"
                    },
                    if w.nether.crossbow_loaded {
                        [0.52, 1.0, 0.62]
                    } else {
                        [0.96, 0.84, 0.49]
                    },
                    0.96,
                );
            }
            if w.transport.burn_timer > 0. {
                for i in 0..16 {
                    let x = i as f32 * 32.;
                    let h = 24. + 18. * ((w.game_time * 12. + i as f32 * 1.1).sin() * 0.5 + 0.5);
                    self.rect(x, 384. - h, 32., h, [0.95, 0.34, 0.06]);
                    self.rect(x + 4., 384. - h * 0.62, 24., h * 0.62, [1.0, 0.72, 0.12]);
                }
                self.rect(198., 270., 116., 16., [0.36, 0.08, 0.04]);
                self.text(208., 274., "BURNING", [1.0, 0.86, 0.28], 1.2);
            }
            if let Some(bob) = &w.transport.bobber {
                if bob.bite > 0. {
                    self.rect(144., 268., 224., 18., [0.06, 0.16, 0.20]);
                    self.text(154., 272., "BITE - PRESS B TO REEL", [0.45, 1.0, 0.75], 1.15);
                }
            }
            if crate::transport_env::is_riding(w) {
                self.rect(118., 288., 276., 16., [0.07, 0.12, 0.16]);
                self.text(128., 292., "RIDING - A JUMP OR B DISMOUNT", [0.96, 0.90, 0.52], 1.02);
            }
            if !w.creative {
                self.rect(295., 30., 211., 15., [0.08, 0.11, 0.15]);
                self.text(
                    301.,
                    33.,
                    &format!(
                        "ARM {}  LV {}  XP {}",
                        w.gear.armor(),
                        w.gear.xp / 20,
                        w.gear.xp
                    ),
                    [0.65, 0.95, 0.91],
                    1.16,
                );
                self.rect(
                    297.,
                    45.,
                    207. * (w.gear.xp % 20) as f32 / 20.,
                    2.,
                    [0.66, 0.95, 0.32],
                );
            }
            if w.gear.marked > 0. {
                for d in [-1., 1.] {
                    for e in [-1., 1.] {
                        for i in 6..10 {
                            self.rect(
                                255. + d * i as f32,
                                191. + e * i as f32,
                                2.,
                                2.,
                                [1., 0.6, 0.18],
                            );
                        }
                    }
                }
            }
            if ui.held == 154 {
                self.rect(187., 219., 138., 22., [0.06, 0.09, 0.14]);
                self.text(
                    193.,
                    223.,
                    &if w.creative {
                        if ui.xbox {
                            "R2 DRAW / RELEASE"
                        } else {
                            "X DRAW / RELEASE"
                        }
                        .to_string()
                    } else {
                        format!(
                            "ARROWS {} / HOLD {}",
                            w.bag.total(36),
                            if ui.xbox { "R2" } else { "X" }
                        )
                    },
                    [0.96, 0.84, 0.49],
                    1.05,
                );
                self.rect(190., 235., 132. * w.gear.charge, 3., [0.56, 0.9, 0.51]);
            } else if w.gear.guard {
                self.text(227., 214., "GUARD", [0.61, 0.94, 1.], 1.35);
            }
        }
        if w.food_state.remaining > 0. {
            self.text(
                340.,
                80.,
                &format!("HUNGER {}S", w.food_state.remaining.ceil() as u32),
                [0.65, 0.8, 0.25],
                1.,
            );
        }
        if !w.creative {
            for i in 0..10 {
                let c = if w.health as usize > i * 2 {
                    [0.86, 0.18, 0.17]
                } else {
                    [0.22, 0.17, 0.17]
                };
                self.rect(10. + i as f32 * 11., 32., 8., 7., c)
            }
            self.text(
                127.,
                32.,
                &format!("HP {}  FOOD {}/20", w.health, w.hunger.food),
                [1.; 3],
                1.1,
            )
        }
        if ui.oxygen < 15.0 {
            self.text(
                10.,
                83.,
                &format!("AIR {}", ui.oxygen.ceil() as u32),
                [0.45, 0.8, 1.],
                1.2,
            );
        }
        if ui.menu == Menu::None && crate::gates::kind(w.seed) == 2 {
            let a = &w.wing;
            let action = if a.hp == 0 {
                "VICTORY   EXIT X256 Z252"
            } else if a.warning() {
                "DODGE NOW"
            } else if a.landed {
                "STRIKE"
            } else if a.furious() {
                "FURY"
            } else {
                "FLIGHT"
            };
            self.rect(6., 48., 350., 23., [0.14, 0.08, 0.12]);
            self.text(
                11.,
                51.,
                &format!("EMBERWING   {} / {}    {}", a.hp, crate::wing::MAX, action),
                [1., 0.87, 0.58],
                1.12,
            );
            self.rect(
                10.,
                64.,
                342. * a.hp as f32 / crate::wing::MAX as f32,
                4.,
                if a.furious() {
                    [1., 0.24, 0.06]
                } else {
                    [0.09, 0.85, 0.81]
                },
            );
        } else if ui.menu == Menu::None {
            self.text(
                10.,
                48.,
                if ui.xbox {
                    if ui.flying {
                        "FLY   A UP  B DOWN   DOUBLE A LAND"
                    } else if ui.sneaking {
                        "SNEAK   L2 USE   R2 MINE"
                    } else {
                        "L2 USE  R2 MINE  X CRAFT  Y BAG  START MENU"
                    }
                } else {
                    "Y BAG  L/R BLOCK  L+R RUN  START MENU"
                },
                [1., 1., 1.],
                1.0,
            );
        }
        if ui.menu == Menu::None && crate::gates::kind(w.seed) != 2 {
            self.text(
                10.,
                61.,
                &format!(
                    "XYZ {:.0} {:.0} {:.0}  CHUNKS {}/1024",
                    w.player[0], w.player[1], w.player[2], self.drawn_chunks
                ),
                [1., 1., 0.8],
                1.0,
            );
        }
        if ui.menu == Menu::None && ui.hit.is_some() {
            self.text(246., 178., "X", [1., 0.65, 0.24], 2.2);
        }
        self.rect(251., 191., 10., 2., [1., 1., 1.]);
        self.rect(255., 187., 2., 10., [1., 1., 1.]);
        if ui.progress > 0. {
            self.rect(222., 207., 68., 6., [0.10, 0.12, 0.12]);
            self.rect(
                224.,
                209.,
                64. * ui.progress.min(1.),
                2.,
                [0.92, 0.78, 0.31],
            );
        }
        if w.bag.enabled {
            for slot in 0..9 {
                let st = w.bag.slots[slot];
                let x = 67. + slot as f32 * 42.;
                self.rect(
                    x,
                    334.,
                    40.,
                    44.,
                    if slot == w.bag.hotbar as usize {
                        [0.82, 0.71, 0.36]
                    } else {
                        [0.1, 0.13, 0.17]
                    },
                );
                self.rect(x + 3., 337., 34., 38., [0.18, 0.21, 0.24]);
                if st.count > 0 && w.enchants.slots[slot].is_some() {
                    let pulse = 0.5 + 0.5 * (w.game_time * 4.2 + slot as f32 * 0.7).sin();
                    self.rect(
                        x + 4.,
                        338.,
                        32.,
                        36.,
                        [0.34 + 0.26 * pulse, 0.14 + 0.12 * pulse, 0.52 + 0.32 * pulse],
                    );
                    let sweep = ((w.game_time * 28. + slot as f32 * 9.) % 32.).floor();
                    self.rect(
                        x + 4. + sweep.min(26.),
                        338.,
                        6.,
                        36.,
                        [0.72 + 0.22 * pulse, 0.42 + 0.22 * pulse, 0.98],
                    );
                }
                self.item_icon(x + 10., 342., 20., 17., st.id as usize);
                self.tool_bar(x + 6., 359., 28., st);
                if st.count > 0 {
                    self.text(x + 7., 363., &st.count.to_string(), [1.; 3], 1.1);
                }
            }
        } else {
            for slot in 0..7 {
                let id = w.hotbar_id(slot as usize);
                let x = 109. + slot as f32 * 42.;
                self.rect(
                    x,
                    334.,
                    40.,
                    44.,
                    if slot == 3 {
                        [0.82, 0.71, 0.36]
                    } else {
                        [0.10, 0.13, 0.17]
                    },
                );
                self.rect(x + 3., 337., 34., 38., [0.18, 0.21, 0.24]);
                self.item_icon(x + 10., 342., 20., 17., id);
                self.text(x + 7., 363., &w.item_count_label(id), [1., 1., 1.], 1.1);
            }
        }
        if ui.menu == Menu::None && w.effects.any() {
            let mut tags: Vec<(String, [f32; 3])> = Vec::new();
            if w.effects.speed > 0. {
                tags.push((format!("SPD {}S", w.effects.speed.ceil() as u32), [0.42, 0.88, 1.0]));
            }
            if w.effects.regen > 0. {
                tags.push((format!("REG {}S", w.effects.regen.ceil() as u32), [1.0, 0.52, 0.78]));
            }
            if w.effects.fire_res > 0. {
                tags.push((format!("FIR {}S", w.effects.fire_res.ceil() as u32), [1.0, 0.66, 0.25]));
            }
            if w.effects.strength > 0. {
                tags.push((format!("STR {}S", w.effects.strength.ceil() as u32), [1.0, 0.42, 0.42]));
            }
            self.rect(295., 49., 212., 16., [0.06, 0.08, 0.13]);
            let mut x = 299.;
            for (lbl, col) in tags {
                self.text(x, 53., &lbl, col, 0.92);
                x += lbl.len() as f32 * 5.6 + 6.;
            }
        }
        if ui.menu == Menu::None && (!w.bag.enabled || w.bag.active().count > 0) {
            let enc = crate::enchant::active_enchant(w);
            if enc.is_some() {
                self.text(140., 306., &enc.label(), [0.84, 0.56, 1.0], 1.15);
            }
            self.text(
                140.,
                321.,
                &format!(
                    "{} x{}",
                    if w.bag.enabled {
                        crate::bag::name(w.bag.active().id)
                    } else {
                        NAMES[w.selected as usize]
                    },
                    if w.bag.enabled {
                        w.bag.active().count.to_string()
                    } else {
                        w.item_count_label(w.selected as usize)
                    }
                ),
                [1., 1., 1.],
                1.3,
            );
        }
        if ui.menu == Menu::None {
            let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
            if let Some((p, _)) = w.ray(eye, crate::world::direction(w.player[3], w.player[4])) {
                let label = match w.get(p[0], p[1], p[2]) {
                    115..=118 => "STEP INTO GATE",
                    119 => "B INSERT END EYE",
                    120 => "EYE SET",
                    121 if w.bag.active().id == 32 => "B SCOOP LAVA",
                    121 => "LAVA",
                    122 => "B USE ANVIL",
                    123 => "B USE ENCHANT TABLE",
                    127 => "B FLIP LEVER ON",
                    128 => "B FLIP LEVER OFF",
                    132 if w.bag.active().id == 222 => "B IGNITE TNT",
                    132 => "TNT - POWER OR FLINT",
                    133 => "B USE BREWING STAND",
                    135 | 136 => "B CYCLE REPEATER DELAY",
                    137 => "B PRESS BUTTON",
                    138 => "BUTTON ACTIVE",
                    144 => "B HOPPER STORE / TAKE",
                    145 => "B TOGGLE DAY / NIGHT SENSOR",
                    146 => "FIRE - X EXTINGUISH",
                    147..=150 if w.bag.active().id == 257 => "B PLACE MINECART",
                    147..=150 => "RAIL TRACK",
                    47 if matches!(w.bag.active().id, 120 | 122) => "B UPGRADE TO NETHERITE",
                    152 => "ANCIENT DEBRIS - DIAMOND PICK",
                    153 => "B CHARGE GLOWSTONE / SET SPAWN",
                    154 => "B COOK FOOD ON CAMPFIRE",
                    56 if w.bag.active().id == 222 => "B IGNITE NETHER FRAME",
                    75 | 76 | 78
                        if w.bag.active().count == 0 && crate::gates::kind(w.seed) == 0 =>
                    {
                        "B CHIME   SUN - DUSK - MOON"
                    }
                    _ if crate::settlers::plan(w, p).is_some() => {
                        crate::settlers::hint(crate::settlers::plan(w, p).unwrap())
                    }
                    _ if w.bag.active().count == 0
                        && crate::gear::waypoint(w, p, ui.slot).is_some() =>
                    {
                        "B WAYSTONE / A TRAVEL"
                    }
                    63 => "GOLD ORE - IRON PICK OR BETTER",
                    64 => "DIAMOND - IRON PICK OR BETTER",
                    5 if crate::frontier::action(w, p).is_some() => "B PEEL LOG",
                    1 | 2 if crate::frontier::action(w, p).is_some() => "B MAKE TRAIL",
                    66 if w.farm_can_use(p) => "B TILL TRAIL",
                    105 if w.garden_action(p) => "B COMPOST 4 LEAVES OR CROPS",
                    60 if w.farm_can_use(p) => "B PLANT",
                    61 if w.farm_can_use(p) => "B FERTILIZE",
                    61 if w.garden_action(p)
                        && w.life.crops.iter().any(|c| c.p == p && c.stage == 7) =>
                    {
                        "B PICK AND REGROW"
                    }
                    61 if w.garden_action(p) => "GROWING",
                    61 => "X HARVEST",
                    9 => "B CRAFTING TABLE",
                    16 => "B OPEN CHEST",
                    17 => "B USE FURNACE",
                    18 | 26 => {
                        if w.game_time >= 300. && w.game_time < 540. {
                            "B SLEEP"
                        } else {
                            "B SET SPAWN - SLEEP AT NIGHT"
                        }
                    }
                    19 | 25 | 27 | 28 => "B OPEN / CLOSE DOOR",
                    _ => "",
                };
                if !label.is_empty() {
                    let remapped;
                    if ui.xbox && (label.starts_with("B ") || label.starts_with("X ")) {
                        remapped = format!(
                            "{}{}",
                            if label.starts_with("B ") { "L2" } else { "R2" },
                            &label[1..]
                        );
                    } else {
                        remapped = String::new();
                    }
                    self.text(
                        130.,
                        250.,
                        if remapped.is_empty() {
                            label
                        } else {
                            &remapped
                        },
                        [1., 0.9, 0.5],
                        1.1,
                    );
                }
            }
        }
        if ui.menu == Menu::None {
            let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
            if let Some(i) =
                w.actor_target(eye, crate::world::direction(w.player[3], w.player[4]), 3.2)
            {
                let a = &w.actors[i];
                if let Some(label) = match w.bag.active().id {
                    229 if w.creative => Some("B NAME TAG".to_owned()),
                    229 if crate::forge::has_anvil(w) => Some("B NAME TAG (1 XP)".to_owned()),
                    229 => Some("NEED ANVIL NEARBY".to_owned()),
                    225..=228 if w.creative => Some(
                        if [5, 4, 6, 9][(w.bag.active().id - 225) as usize] == a.kind {
                            "B SPAWN BABY"
                        } else {
                            "MATCH EGG TO ANIMAL"
                        }
                        .to_owned(),
                    ),
                    _ => w.herd_hint(i),
                } {
                    self.rect(156., 245., 200., 16., [0.08, 0.12, 0.13]);
                    let label = if ui.xbox {
                        label.replacen("B ", "L2 ", 1)
                    } else {
                        label
                    };
                    self.text(162., 248., &label, [0.7, 1., 0.72], 1.15);
                }
                self.rect(166., 226., 180., 18., [0.08, 0.12, 0.13]);
                self.text(
                    172.,
                    230.,
                    &format!(
                        "{} HP {}",
                        if w.tags[i].is_empty() {
                            a.name()
                        } else {
                            &w.tags[i]
                        },
                        a.health
                    ),
                    [1., 0.85, 0.4],
                    1.1,
                );
            }
        }
        match ui.menu {
            Menu::None => {}
            Menu::Help => {
                self.rect(39., 65., 434., 250., [0.06, 0.10, 0.14]);
                let lines = if ui.xbox {
                    [
                        "BRICKRUST   /   XBOX   /   BRICK LABELS",
                        "LEFT MOVE   RIGHT LOOK   L3 RUN",
                        "A JUMP   B SNEAK / DIVE   L+R RUN",
                        "R2 MINE / ATTACK   L2 USE / PLACE",
                        "X CRAFT / CATALOG   Y INVENTORY",
                        "L1/R1 SLOT   R3 OR UP CAMERA",
                        "LEFT EMOTE   DOWN DROP ONE   RIGHT BAG",
                        "CREATIVE DOUBLE A FLY   A UP   B DOWN",
                        "MENUS A SELECT   B BACK   X SPLIT",
                        "SELECT + L1 SWITCH TO CLASSIC",
                        "START PAUSE   SELECT+R1 CAMERA",
                        "START + SELECT 2S SAVE AND EXIT",
                    ]
                } else {
                    [
                        "BRICKRUST CONTROLS",
                        "LEFT STICK MOVE  DPAD EMOTES  RIGHT LOOK",
                        "A JUMP  HOLD X MINE / ATTACK  B PLACE",
                        "L/R HOTBAR Y BAG SELECT+R CAMERA",
                        "IN BAG: A MOVE  X HALF / PLACE ONE",
                        "BAG: Y EQUIP/QUICK  R REPAIR GEAR",
                        "CRAFT: UP/DOWN CHOOSE  A CRAFT",
                        "L/R SELECT HOTBAR   B CLOSE MENU",
                        "WORKBENCH MUST BE PLACED NEARBY",
                        "L+R HOLD RUN   START PAUSE / SETTINGS",
                        "START + SELECT 2S SAVE AND EXIT",
                        "SELECT + L1   SWITCH TO XBOX PAD",
                    ]
                };
                for (i, l) in lines.iter().enumerate() {
                    self.text(51., 77. + i as f32 * 18., l, [0.96, 0.97, 0.93], 1.2)
                }
            }
            Menu::Catalog | Menu::Craft if ui.browser.typing => {
                let b = ui.browser;
                self.rect(39., 48., 434., 280., [0.045, 0.085, 0.13]);
                self.text(
                    55.,
                    63.,
                    if b.tag.is_some() {
                        "NAME TAG"
                    } else if ui.menu == Menu::Catalog {
                        "FIND AN ITEM"
                    } else {
                        "FIND RECIPE OR INGREDIENT"
                    },
                    [0.59, 0.93, 0.81],
                    1.45,
                );
                self.rect(53., 85., 405., 30., [0.12, 0.21, 0.25]);
                self.text(
                    66.,
                    94.,
                    &format!("{}  _", b.draft()),
                    [1., 0.91, 0.62],
                    1.55,
                );
                for (i, &ch) in crate::workshop::LETTERS.iter().enumerate() {
                    let x = 54. + (i % 9) as f32 * 45.;
                    let y = 126. + (i / 9) as f32 * 35.;
                    self.rect(
                        x,
                        y,
                        41.,
                        31.,
                        if b.key == i {
                            [0.26, 0.58, 0.34]
                        } else {
                            [0.13, 0.2, 0.28]
                        },
                    );
                    self.text(x + 15., y + 9., &(ch as char).to_string(), [1.; 3], 1.6);
                }
                self.text(
                    54.,
                    276.,
                    "A TYPE   X DELETE   L CLEAR",
                    [1., 0.88, 0.58],
                    1.25,
                );
                self.text(
                    54.,
                    300.,
                    if b.tag.is_some() {
                        "R1 JEB_    Y APPLY    B CANCEL"
                    } else {
                        "Y SEARCH   B CANCEL"
                    },
                    [0.64, 0.93, 0.92],
                    1.25,
                );
            }
            Menu::Catalog => {
                let b = ui.browser;
                self.rect(39., 48., 434., 276., [0.055, 0.095, 0.14]);
                self.text(
                    53.,
                    57.,
                    &format!(
                        "{}  {}   {}/{}",
                        crate::workshop::GROUPS[b.group],
                        b.query,
                        if b.rows.is_empty() {
                            0
                        } else {
                            ui.cursor / 36 + 1
                        },
                        (b.rows.len() + 35) / 36
                    ),
                    [0.59, 0.95, 0.8],
                    1.35,
                );
                self.text(
                    53.,
                    74.,
                    "X GROUP   Y SEARCH   L/R SLOT   A GIVE   B CLOSE",
                    [1., 0.9, 0.66],
                    1.08,
                );
                let start = ui.cursor / 36 * 36;
                for (i, index) in b.rows.iter().enumerate().skip(start).take(36) {
                    let id = crate::bag::CATALOG[*index];
                    let x = 54. + ((i - start) % 9) as f32 * 45.;
                    let y = 91. + ((i - start) / 9) as f32 * 44.;
                    self.rect(
                        x,
                        y,
                        41.,
                        40.,
                        if i == ui.cursor {
                            [0.29, 0.58, 0.27]
                        } else {
                            [0.14, 0.19, 0.23]
                        },
                    );
                    self.item_icon(x + 8., y + 3., 24., 22., id as usize);
                    self.text(x + 4., y + 28., &w.owned_count(id).to_string(), [1.; 3], 1.);
                }
                if let Some(index) = b.rows.get(ui.cursor) {
                    let id = crate::bag::CATALOG[*index];
                    self.text(54., 276., crate::bag::name(id), [1.; 3], 1.3);
                    self.text(
                        54.,
                        299.,
                        &format!(
                            "OWNED {}   MAX {}    SLOT {}  {}",
                            w.owned_count(id),
                            crate::bag::limit(id),
                            w.bag.hotbar + 1,
                            crate::bag::name(w.bag.active().id)
                        ),
                        [0.68, 0.88, 0.98],
                        1.03,
                    );
                } else {
                    self.text(55., 148., "NO MATCH   X GROUP OR Y SEARCH", [1.; 3], 1.3);
                }
            }
            Menu::Sleep => {
                self.rect(137., 280., 238., 34., [0.05, 0.07, 0.12]);
                self.text(151., 290., "SLEEPING - B LEAVE BED", [0.8, 0.9, 1.], 1.3);
                if let Some(s) = &w.sleep {
                    self.rect(
                        139.,
                        310.,
                        234. * (s.elapsed / 5.).min(1.),
                        3.,
                        [0.4, 0.5, 0.7],
                    );
                }
            }
            Menu::Inventory if w.bag.enabled => self.board37(w, ui.cursor, false),
            Menu::Inventory => {
                self.rect(39., 65., 434., 250., [0.06, 0.10, 0.14]);
                self.text(
                    53.,
                    77.,
                    "INVENTORY   A EQUIP   X CRAFT   B CLOSE",
                    [1., 1., 1.],
                    1.2,
                );
                for i in 0..24 {
                    let id = i + 1;
                    let x = 53. + (i % 4) as f32 * 102.;
                    let y = 99. + (i / 4) as f32 * 28.;
                    self.rect(
                        x,
                        y,
                        97.,
                        26.,
                        if i == ui.cursor {
                            [0.35, 0.65, 0.22]
                        } else {
                            [0.14, 0.19, 0.23]
                        },
                    );
                    self.item_icon(x + 4., y + 5., 14., 14., id);
                    self.text(x + 22., y + 3., NAMES[id], [1., 1., 1.], 0.95);
                    self.text(
                        x + 22.,
                        y + 15.,
                        &format!(
                            "{}",
                            if w.creative {
                                "INF".into()
                            } else {
                                w.inventory[id].to_string()
                            }
                        ),
                        [0.91, 0.81, 0.40],
                        1.2,
                    );
                }
                self.text(
                    53.,
                    279.,
                    &format!(
                        "TOOLS {} / {} / {}   WOOL {}   MEAT {}",
                        w.tools[0], w.tools[1], w.tools[2], w.inventory[29], w.inventory[30]
                    ),
                    [0.9, 0.9, 0.7],
                    1.1,
                );
                self.text(
                    53.,
                    298.,
                    "L HEAL:3 LEAVES +6HP   R EQUIP TOOL",
                    [0.7, 0.8, 0.9],
                    1.0,
                );
            }
            Menu::CraftGrid => self.board37(
                w,
                if ui.cursor < 10 {
                    41 + ui.cursor
                } else {
                    ui.cursor - 10
                },
                true,
            ),
            Menu::Craft => self.book37(w, ui),
            Menu::Chest if w.containers.enabled => self.chest37(w, ui),
            Menu::Atlas => {
                self.rect(38., 30., 436., 318., [0.04, 0.09, 0.12]);
                self.text(
                    56.,
                    45.,
                    "OVERWORLD   /   512 X 512",
                    [0.98, 0.87, 0.51],
                    1.65,
                );
                self.text(
                    56.,
                    69.,
                    if w.creative {
                        "CREATIVE   /   RIDE FROM ANYWHERE"
                    } else if crate::highlands::near(w).is_some() {
                        "AT STATION   /   ROUTES OPEN"
                    } else {
                        "WALK TO A STATION TO RIDE"
                    },
                    [0.61, 0.87, 0.8],
                    1.2,
                );
                for (i, &(name, x, z)) in crate::highlands::STOPS.iter().enumerate() {
                    let y = 94. + i as f32 * 19.;
                    if ui.cursor == i {
                        self.rect(50., y - 4., 412., 18., [0.18, 0.37, 0.33])
                    }
                    let c = if ui.route == Some(i) {
                        [1., 0.75, 0.29]
                    } else {
                        [0.89, 0.95, 0.91]
                    };
                    self.text(60., y, name, c, 1.3);
                    self.text(
                        222.,
                        y,
                        &format!("X{:03}  Z{:03}", x, z),
                        [0.72, 0.84, 0.88],
                        1.2,
                    );
                    let d = crate::highlands::dist(w, i);
                    self.text(
                        376.,
                        y,
                        &if d <= 6. {
                            "HERE".into()
                        } else {
                            format!("{:.0} M", d)
                        },
                        c,
                        1.2,
                    );
                }
                self.text(
                    58.,
                    314.,
                    "A TRACK   X RIDE WITH MAP   B CLOSE",
                    [1., 0.85, 0.49],
                    1.5,
                );
            }
            Menu::Worlds => {
                self.rect(48., 48., 416., 286., [0.05, 0.08, 0.13]);
                self.text(
                    69.,
                    66.,
                    "OVERWORLD REGIONS   A GO   B BACK",
                    [0.96, 0.9, 0.71],
                    1.55,
                );
                for n in 0..11 {
                    let y = 86. + n as f32 * 18.;
                    let target = crate::realms::target(ui.slot, n);
                    let label = if n < 3 {
                        format!("WORLD {}  OVERWORLD", n + 1)
                    } else {
                        format!("WORLD {}  {}", ui.slot % 3 + 1, crate::realms::NAMES[n - 2])
                    };
                    let c = if target.is_none() {
                        [0.48; 3]
                    } else if n == 3 {
                        [1., 0.64, 0.34]
                    } else if n >= 5 {
                        [0.52, 1., 0.67]
                    } else if n == 4 {
                        [0.45, 0.91, 1.]
                    } else {
                        [0.9, 0.94, 0.99]
                    };
                    if ui.cursor == n {
                        self.rect(61., y - 5., 389., 18., [0.18, 0.32, 0.36]);
                    }
                    self.text(75., y, &label, c, 1.55);
                    self.text(
                        313.,
                        y,
                        if target == Some(ui.slot) {
                            "HERE"
                        } else if target.is_none() {
                            "LOCKED"
                        } else if n < 3 && ui.slot < 3 {
                            "OPEN"
                        } else {
                            "TRAVEL"
                        },
                        c,
                        1.36,
                    );
                }
                self.text(
                    69.,
                    288.,
                    "TRAVEL KEEPS YOUR BAG AND HEALTH",
                    [0.85, 0.9, 0.96],
                    1.24,
                );
                self.text(
                    69.,
                    307.,
                    "RETURN TO SURFACE TO CHANGE WORLD",
                    [0.72, 0.79, 0.87],
                    1.24,
                );
            }
            Menu::Chest | Menu::Furnace if w.containers.enabled => {
                let chest = ui.menu == Menu::Chest;
                let n = if chest {
                    w.container_slots(ui.object).map_or(27, |s| s.len())
                } else {
                    3
                };
                self.rect(39., 54., 434., 266., [0.13; 3]);
                self.text(
                    51.,
                    65.,
                    if chest {
                        if n == 54 {
                            "54 SLOTS    Y SORT    L STORE MATCHES"
                        } else {
                            "27 SLOTS    Y SORT    L STORE MATCHES"
                        }
                    } else {
                        "FURNACE - INPUT / FUEL / OUTPUT"
                    },
                    [1.; 3],
                    1.1,
                );
                if let Some(slots) = w.container_slots(ui.object) {
                    for (i, st) in slots.iter().enumerate() {
                        let x = if chest {
                            54. + (i % 9) as f32 * 45.
                        } else {
                            85. + i as f32 * 125.
                        };
                        let y = if chest {
                            if n == 54 {
                                80. + (i / 9) as f32 * 20.
                            } else {
                                85. + (i / 9) as f32 * 29.
                            }
                        } else {
                            110.
                        };
                        self.rect(
                            x,
                            y,
                            41.,
                            if n == 54 { 19. } else { 27. },
                            if ui.cursor == i {
                                [0.5, 0.65, 0.25]
                            } else {
                                [0.33; 3]
                            },
                        );
                        self.item_icon(
                            x + 3.,
                            y + 2.,
                            17.,
                            if n == 54 { 15. } else { 18. },
                            st.id as usize,
                        );
                        if st.count > 0 {
                            self.text(
                                x + 23.,
                                y + if n == 54 { 6. } else { 10. },
                                &st.count.to_string(),
                                [1.; 3],
                                1.08,
                            );
                        }
                    }
                }
                if !chest {
                    if let Some(o) = w.objects.get(ui.object) {
                        if let Some(crate::container_world::Contents::Furnace { f, .. }) =
                            w.containers.entries.get(&o.p)
                        {
                            self.text(
                                65.,
                                153.,
                                &format!("COOK {}/200   BURN {} TICKS", f.cook, f.burn),
                                [1., 0.8, 0.4],
                                1.,
                            );
                        }
                    }
                }
                let label_y = if n == 54 { 202. } else { 176. };
                self.text(54., label_y, "BAG / HOTBAR", [0.71, 0.88, 1.], 1.);
                let picked = if ui.cursor < n {
                    w.container_slots(ui.object)
                        .and_then(|v| v.get(ui.cursor).copied())
                } else {
                    w.bag.slots.get(ui.cursor - n).copied()
                };
                if let Some(st) = picked.filter(|s| s.count > 0) {
                    self.text(
                        207.,
                        label_y,
                        &format!("{}  X{}", crate::bag::name(st.id), st.count),
                        [1., 0.92, 0.62],
                        1.,
                    );
                }
                for i in 0..36 {
                    let st = w.bag.slots[i];
                    let x = 54. + (i % 9) as f32 * 45.;
                    let y = if n == 54 {
                        212. + (i / 9) as f32 * 19.
                    } else {
                        190. + (i / 9) as f32 * 26.
                    };
                    self.rect(
                        x,
                        y,
                        41.,
                        if n == 54 { 18. } else { 24. },
                        if ui.cursor == i + n {
                            [0.5, 0.65, 0.25]
                        } else {
                            [0.25; 3]
                        },
                    );
                    self.item_icon(x + 4., y + 2., 18., 16., st.id as usize);
                    if st.count > 0 {
                        self.text(
                            x + 24.,
                            y + if n == 54 { 6. } else { 9. },
                            &st.count.to_string(),
                            [1.; 3],
                            1.06,
                        );
                    }
                }
                self.text(
                    51.,
                    298.,
                    &format!(
                        "A STACK X HALF R QUICK B CLOSE | CURSOR {} x{}",
                        crate::bag::name(w.bag.cursor.id),
                        w.bag.cursor.count
                    ),
                    [1., 0.85, 0.5],
                    0.8,
                );
                self.text(
                    51.,
                    310.,
                    &format!(
                        "LEGACY OVERFLOW {} (AUTO RECLAIM)",
                        w.container_overflow(ui.object)
                    ),
                    [0.8; 3],
                    0.8,
                );
            }
            Menu::Chest => {
                self.rect(39., 65., 434., 250., [0.06, 0.1, 0.14]);
                self.text(53., 77., "CHEST  A PUT  X TAKE  B BACK", [1.; 3], 1.2);
                if let Some(o) = w.objects.get(ui.object) {
                    for id in 1..=24 {
                        let i = id - 1;
                        let x = 53. + (i % 4) as f32 * 102.;
                        let y = 99. + (i / 4) as f32 * 28.;
                        if i == ui.cursor {
                            self.rect(x, y, 97., 26., [0.3, 0.34, 0.21]);
                        }
                        self.item_icon(x + 3., y + 4., 14., 14., id);
                        self.text(x + 21., y + 2., NAMES[id], [1.; 3], 0.95);
                        self.text(
                            x + 21.,
                            y + 14.,
                            &format!("{} / {}", w.inventory[id], o.slots[id]),
                            [1., 0.85, 0.5],
                            1.0,
                        );
                    }
                    self.text(
                        53.,
                        280.,
                        "BAG / CHEST   L+A PUT ALL  R+X TAKE ALL",
                        [0.8, 0.9, 0.95],
                        1.0,
                    );
                }
            }
            Menu::Brew => {
                self.rect(48., 66., 416., 248., [0.07, 0.08, 0.14]);
                self.text(66., 82., "BREWING STAND   A BREW   B BACK", [1.; 3], 1.2);
                self.text(
                    66.,
                    104.,
                    &format!("GLASS BOTTLES: {}   B IN WORLD TO DRINK", w.bag.total(84)),
                    [0.72, 0.92, 1.0],
                    1.0,
                );
                for (i, r) in crate::alchemy::BREWS.iter().enumerate() {
                    let y = 134. + i as f32 * 38.;
                    if i == ui.cursor {
                        self.rect(62., y - 5., 388., 30., [0.22, 0.18, 0.36]);
                    }
                    self.text(
                        70.,
                        y,
                        &format!(
                            "{}. {} - {} + BOTTLE",
                            i + 1,
                            r.name,
                            crate::bag::name(r.ingredient)
                        ),
                        [0.96, 0.96, 1.0],
                        1.0,
                    );
                    self.text(84., y + 13., r.duration, [0.82, 0.90, 0.64], 0.9);
                }
            }
            Menu::Enchant => {
                self.rect(50., 64., 412., 254., [0.08, 0.06, 0.14]);
                self.text(68., 80., "ENCHANT TABLE   A APPLY   B BACK", [1.; 3], 1.2);
                let power = crate::enchant::nearest_table(w)
                    .map(|p| crate::enchant::bookshelf_power(w, p))
                    .unwrap_or(0);
                let held = w.bag.active();
                let enc = crate::enchant::active_enchant(w);
                let held_str = if held.count == 0 {
                    "EMPTY HAND".to_owned()
                } else if enc.is_some() {
                    format!("{} - {}", crate::bag::name(held.id), enc.label())
                } else {
                    crate::bag::name(held.id).to_owned()
                };
                self.text(
                    68.,
                    102.,
                    &format!("BOOKSHELVES {} / 15   XP {}", power, w.gear.xp),
                    [0.72, 0.92, 1.0],
                    1.05,
                );
                self.text(
                    68.,
                    120.,
                    &format!("ITEM: {}", held_str),
                    [0.92, 0.72, 1.0],
                    1.0,
                );
                let kind_lbl = match crate::enchant::primary_kind(held.id) {
                    Some(crate::enchant::SHARPNESS) => "SHARPNESS",
                    Some(crate::enchant::EFFICIENCY) => "EFFICIENCY",
                    Some(crate::enchant::PROTECTION) => "PROTECTION",
                    Some(crate::enchant::UNBREAKING) => "UNBREAKING",
                    _ => "SELECT TOOL OR ARMOR",
                };
                let rows = [
                    format!("1. {} I   - 1 XP + 1 GEM   SHELF 0+", kind_lbl),
                    format!("2. {} II  - 3 XP + 2 GEM   SHELF 5+", kind_lbl),
                    format!("3. {} III - 5 XP + 3 GEM   SHELF 12+", kind_lbl),
                    "4. DISENCHANT ITEM - REFUND XP".to_owned(),
                ];
                for (i, line) in rows.iter().enumerate() {
                    let y = 148. + i as f32 * 34.;
                    if i == ui.cursor {
                        self.rect(64., y - 5., 384., 26., [0.28, 0.16, 0.40]);
                    }
                    self.text(72., y, line, [0.96, 0.95, 1.0], 1.02);
                }
                self.text(
                    68.,
                    290.,
                    "X APPLY UNBREAKING   RING 5X5 BOOKSHELVES BOOST POWER",
                    [0.78, 0.84, 0.94],
                    0.92,
                );
            }
            Menu::Anvil => {
                self.rect(55., 72., 402., 238., [0.07, 0.09, 0.13]);
                self.text(72., 88., "ANVIL   A APPLY   B BACK", [1.; 3], 1.25);
                let held = w.bag.active();
                let max_w = crate::registry::initial_wear(held.id);
                let held_name = if held.count == 0 {
                    "EMPTY HAND".to_owned()
                } else if max_w > 0 {
                    format!("{}  {}/{}", crate::bag::name(held.id), held.wear, max_w)
                } else {
                    crate::bag::name(held.id).to_owned()
                };
                self.text(
                    72.,
                    112.,
                    &format!("HELD: {}   XP: {}", held_name, w.gear.xp),
                    [0.92, 0.88, 0.56],
                    1.05,
                );
                let mat_label = crate::forge::repair_material(held.id)
                    .map(|m| format!("1 {} + 2 XP", crate::bag::name(m)))
                    .unwrap_or_else(|| "HOLD WORN TOOL/ARMOR".to_owned());
                let rows = [
                    format!("1. REPAIR HELD TO FULL  - {}", mat_label),
                    "2. COMBINE TWO WORN COPIES - +12 PCT / 2 XP".to_owned(),
                    format!(
                        "3. NAME NEAREST CREATURE - TAGS {} / 1 XP",
                        w.bag.total(229)
                    ),
                ];
                for (i, line) in rows.iter().enumerate() {
                    let y = 148. + i as f32 * 40.;
                    if i == ui.cursor {
                        self.rect(68., y - 6., 376., 28., [0.24, 0.30, 0.20]);
                    }
                    self.text(76., y, line, [0.95, 0.96, 0.92], 1.1);
                }
                self.text(
                    72.,
                    276.,
                    "SURVIVAL NAMING: USE HERE OR HOLD TAG NEAR ANVIL",
                    [0.75, 0.84, 0.92],
                    0.95,
                );
            }
            Menu::Furnace => {
                self.rect(55., 75., 402., 234., [0.06, 0.1, 0.14]);
                self.text(72., 92., "FURNACE A PUT/TAKE X REMOVE B BACK", [1.; 3], 1.1);
                if let Some(o) = w.objects.get(ui.object) {
                    let labels = [
                        format!("INPUT: {} {}", NAMES[o.input as usize], o.input_n),
                        format!("COAL: {}  HEAT: {}", o.fuel, o.flags),
                        format!("OUTPUT: {} {}", NAMES[o.output as usize], o.output_n),
                    ];
                    for (i, l) in labels.iter().enumerate() {
                        let y = 138. + i as f32 * 37.;
                        if ui.cursor == i {
                            self.rect(68., y - 4., 376., 28., [0.3, 0.34, 0.21]);
                        }
                        self.text(77., y, l, [1.; 3], 1.3);
                    }
                    self.text(
                        77.,
                        255.,
                        &format!("PROGRESS {:.1} / 10 SEC", o.timer),
                        [1., 0.85, 0.5],
                        1.1,
                    );
                    self.text(
                        77.,
                        278.,
                        "WOOD->COAL COBBLE->CUT STONE",
                        [0.8, 0.9, 0.95],
                        1.1,
                    );
                }
            }
            Menu::Emotes => {
                self.rect(25., 90., 180., 172., [0.06, 0.1, 0.14]);
                self.text(38., 103., "EMOTES  A PLAY", [1.; 3], 1.25);
                for (i, n) in ["WAVE", "CHEER", "POINT", "SIT"].iter().enumerate() {
                    let y = 136. + i as f32 * 28.;
                    if i == ui.cursor {
                        self.rect(34., y - 4., 160., 23., [0.3, 0.34, 0.21]);
                    }
                    self.text(43., y, n, [1.; 3], 1.4);
                }
                self.text(
                    28.,
                    276.,
                    "B BACK  LEFT STICK MOVES IN GAME",
                    [0.9, 0.9, 0.8],
                    1.1,
                );
            }
            Menu::Skins => {
                self.rect(45., 65., 422., 250., [0.06, 0.1, 0.14]);
                self.text(60., 80., "SKINS  A APPLY  B BACK", [1.; 3], 1.5);
                let start = ui.cursor.saturating_sub(7);
                for (i, (name, skin)) in ui.skins.iter().enumerate().skip(start).take(8) {
                    if name == "No skin" {
                        self.text(63., 114., "NO SKINS IN DATA/SKINS", [1.; 3], 1.2);
                        continue;
                    }
                    let name = name.trim_start_matches("Bedrock").to_owned();
                    let y = 114. + (i - start) as f32 * 22.;
                    if i == ui.cursor {
                        self.rect(56., y - 3., 210., 21., [0.3, 0.34, 0.21]);
                    }
                    self.text(
                        63.,
                        y,
                        &if name.len() > 20 {
                            format!("{}...", &name[..18])
                        } else {
                            name.clone()
                        },
                        [0.95, 0.96, 0.92],
                        1.2,
                    );
                    if skin.slim {
                        self.text(218., y, "S", [0.7, 0.9, 1.], 1.2);
                    }
                }
                self.preview_skin(346., 123.);
                self.text(
                    288.,
                    275.,
                    if self.player_skin.slim {
                        "SLIM"
                    } else {
                        "CLASSIC"
                    },
                    [1., 0.85, 0.5],
                    1.4,
                );
                self.text(
                    60.,
                    297.,
                    "CUSTOM: DATA/SKINS/*.BRSKIN",
                    [0.8, 0.85, 0.9],
                    1.0,
                );
            }
            Menu::Trade if w.economy.enabled => {
                self.rect(45., 62., 422., 260., [0.06, 0.10, 0.14]);
                let t = w.economy.traders[ui.trader.min(11)];
                self.text(
                    62.,
                    78.,
                    &format!(
                        "{}  A TRADE  B CLOSE",
                        crate::trading::profession_name(t.profession)
                    ),
                    [1.; 3],
                    1.25,
                );
                self.text(
                    62.,
                    100.,
                    &format!(
                        "XP {}  EMERALD {}  {}",
                        t.xp,
                        w.bag.total(39),
                        if t.locked {
                            "LOCKED PROFESSION"
                        } else {
                            "NEW PROFESSION"
                        }
                    ),
                    [0.4, 1., 0.5],
                    0.95,
                );
                if let Some(offers) = crate::trading::offers(&t) {
                    for (i, o) in offers.iter().enumerate() {
                        let y = 131. + i as f32 * 42.;
                        if i == ui.cursor {
                            self.rect(57., y - 4., 397., 37., [0.28, 0.34, 0.21]);
                        }
                        self.item_icon(65., y, 19., 19., o.input as usize);
                        self.text(
                            91.,
                            y,
                            &format!(
                                "{} {} > {} {}",
                                o.cost,
                                crate::bag::name(o.input),
                                o.output.count,
                                crate::bag::name(o.output.id)
                            ),
                            [0.96; 3],
                            0.95,
                        );
                        self.text(
                            91.,
                            y + 17.,
                            &format!(
                                "LEFT {}/{}  +{} XP  {}",
                                o.max.saturating_sub(t.uses[i]),
                                o.max,
                                o.xp,
                                if t.xp < o.unlock {
                                    "LOCKED"
                                } else if t.uses[i] >= o.max {
                                    "SOLD OUT"
                                } else {
                                    "READY"
                                }
                            ),
                            [0.8, 0.85, 0.7],
                            0.85,
                        );
                    }
                } else {
                    self.text(62., 148., "PLACE A BED AND ONE JOBSITE:", [1.; 3], 1.1);
                    self.text(
                        62.,
                        178.,
                        "SMITHING TABLE / FLETCHING TABLE / LOOM",
                        [0.8, 0.9, 0.7],
                        0.9,
                    );
                }
                self.text(
                    62.,
                    272.,
                    &format!(
                        "JOB {}  RESTOCK {}/2",
                        if t.job.is_some() { "LINKED" } else { "MISSING" },
                        t.restocks
                    ),
                    [0.8, 0.85, 0.9],
                    0.95,
                );
                self.text(
                    62.,
                    289.,
                    &format!(
                        "DAY {} WORK {:.1} COOL {:.1}",
                        w.economy.day, t.work, t.cooldown
                    ),
                    [0.8, 0.85, 0.9],
                    0.95,
                );
            }
            Menu::Trade => {
                self.rect(65., 80., 382., 218., [0.06, 0.1, 0.14]);
                self.text(82., 96., "VILLAGER  A TRADE  B BACK", [1.; 3], 1.4);
                for (i, l) in [
                    "8 DIRT -> 1 WOOD",
                    "4 COBBLE -> 1 COAL",
                    "4 LEAVES -> 2 PLANKS",
                ]
                .iter()
                .enumerate()
                {
                    let y = 141. + i as f32 * 34.;
                    if i == ui.cursor {
                        self.rect(78., y - 4., 350., 27., [0.3, 0.34, 0.21]);
                    }
                    self.text(88., y, l, [0.95, 0.96, 0.92], 1.4);
                }
                self.text(
                    82.,
                    265.,
                    "SAVE AFTER EACH TRADE - SHORT COOLDOWN",
                    [0.8, 0.85, 0.9],
                    0.95,
                );
            }
            Menu::Settings => {
                self.rect(55., 67., 402., 241., [0.06, 0.1, 0.14]);
                self.text(72., 82., "SETTINGS  A CHANGE  B BACK", [1., 1., 1.], 1.4);
                for (i, l) in ui.settings.labels().iter().enumerate() {
                    let y = 115. + i as f32 * 24.;
                    if i == ui.cursor {
                        self.rect(67., y - 4., 377., 23., [0.32, 0.36, 0.21]);
                    }
                    self.text(75., y, l, [0.95, 0.96, 0.92], 1.5);
                }
            }
            Menu::Title => self.front_page(ui),
            Menu::Pause => {
                self.rect(88., 70., 336., 265., [0.06, 0.10, 0.14]);
                self.text(117., 87., "PAUSED", [1., 1., 1.], 1.8);
                let mode = format!("MODE: {}", if w.creative { "CREATIVE" } else { "SURVIVAL" });
                let choices = [
                    "RESUME",
                    "SAVE NOW",
                    &mode,
                    "RETURN HOME",
                    if ui.slot >= 27 {
                        "FIND RETURN GATE"
                    } else if ui.slot >= 24 {
                        "WORLD MAP"
                    } else {
                        "OVERWORLD REGIONS"
                    },
                    "SAVE AND EXIT",
                    "SETTINGS",
                    ui.settings.camera_label(),
                    "SAVE TO MAIN MENU",
                ];
                for (i, label) in choices.iter().enumerate() {
                    let y = 118. + i as f32 * 24.;
                    if i == ui.cursor {
                        self.rect(107., y - 4., 298., 25., [0.32, 0.36, 0.21])
                    }
                    self.text(117., y, label, [0.95, 0.96, 0.92], 1.5)
                }
            }
        }
        if ui.menu != Menu::Title && !ui.toast.is_empty() {
            let toast_y = if matches!(ui.menu, Menu::Inventory | Menu::CraftGrid | Menu::Chest) {
                347.
            } else if matches!(
                ui.menu,
                Menu::Chest | Menu::Furnace | Menu::Craft | Menu::Catalog
            ) {
                28.
            } else {
                307.
            };
            let width = (ui.toast.len() as f32 * 6. * 1.15 + 12.).min(500.);
            self.rect((512. - width) / 2., toast_y, width, 18., [0.13, 0.17, 0.12]);
            self.text(
                (512. - width) / 2. + 6.,
                toast_y + 4.,
                ui.toast,
                [1., 0.89, 0.52],
                1.15,
            )
        }
        (self.gl.Disable)(0x0b71);
        (self.gl.Disable)(0x0b44);
        (self.gl.Uniform1f)(self.light, 1.);
        (self.gl.UniformMatrix4fv)(self.mvp, 1, 0, identity().as_ptr());
        (self.gl.BindBuffer)(0x8892, self.scratch);
        (self.gl.BufferData)(
            0x8892,
            (self.ui.len() * 32) as isize,
            self.ui.as_ptr() as _,
            0x88e0,
        );
        self.attribs();
        (self.gl.DrawArrays)(4, 0, self.ui.len() as i32);
    }

    fn emberwing(&mut self, a: &crate::wing::Wing) {
        if a.hp == 0 && a.fall <= 0. {
            return;
        }
        let f = if a.hp == 0 { a.fall / 1.5 } else { 1. };
        let (s, c) = a.yaw.sin_cos();
        let point = |x: f32, y: f32, z: f32| {
            [
                a.pos[0] + (x * c + z * s) * f,
                a.pos[1] + y * f + (1. - f) * 2.,
                a.pos[2] + (z * c - x * s) * f,
            ]
        };
        let copper = if a.flash > 0. {
            [1., 0.92, 0.72]
        } else if a.furious() {
            [0.94, 0.19, 0.05]
        } else {
            [0.81, 0.34, 0.09]
        };
        let dark = [0.23, 0.09, 0.08];
        let bone = [1., 0.86, 0.54];
        let teal = [0.09, 0.66, 0.64];
        let mut piece = |x, y, z, size: [f32; 3], col| {
            self.actor_cube(point(x, y, z), size.map(|v| v * f), col, a.yaw)
        };
        piece(0., 0., 0., [1.65, 1.38, 2.75], copper);
        piece(0., -0.46, 0.18, [1.31, 0.64, 2.6], bone);
        piece(0., 0.23, 1.35, [1.04, 1.08, 1.22], copper);
        piece(0., 0.45, 2.12, [1.35, 1.02, 1.22], copper);
        piece(0., 0.22, 2.91, [1., 0.46, 0.76], dark);
        piece(
            0.,
            if a.warning() { -0.42 } else { -0.07 },
            2.8,
            [0.94, 0.17, 0.83],
            bone,
        );
        if a.warning() {
            piece(0., -0.18, 2.88, [0.77, 0.29, 0.8], [1., 0.22, 0.03])
        }
        let beat = if a.landed {
            0.14
        } else {
            (a.t * 5.).cos() * 0.54
        };
        for side in [-1., 1.] {
            piece(side * 0.48, 0.55, 2.75, [0.34, 0.32, 0.12], dark);
            piece(side * 0.5, 0.56, 2.83, [0.17, 0.2, 0.1], [0.37, 1., 0.94]);
            piece(side * 0.6, 0.97, 1.96, [0.35, 0.48, 0.62], bone);
            piece(side * 0.76, 1.29, 1.62, [0.24, 0.32, 0.79], bone);
            piece(side * 0.73, -0.75, -0.68, [0.54, 0.86, 0.68], dark);
            for toe in [-0.13, 0.13] {
                piece(side * 0.73 + toe, -1.18, -0.46, [0.15, 0.19, 0.56], bone);
            }
            for i in 0..8 {
                let r = i as f32;
                let span = 0.82 + r * 0.47;
                let up = 0.45 + beat * span + (r * 0.42).sin() * 0.68;
                let edge = 1.03 - (r - 3.).abs() * 0.21;
                let len = 2.94 - r * 0.31;
                piece(side * span, up, edge, [0.54, 0.41, 0.43], copper);
                piece(
                    side * span,
                    up - 0.14,
                    edge - len * 0.5,
                    [0.52, 0.26, len],
                    if i % 3 == 0 { dark } else { teal },
                );
                piece(side * span, up - 0.19, edge - len, [0.5, 0.23, 0.46], bone);
            }
        }
        for i in 0..9 {
            let r = i as f32;
            let width = 0.93 - r * 0.085;
            piece(
                (a.t * 3. - r * 0.4).sin() * r * 0.095,
                0.08 + r * 0.047,
                -1.5 - r * 0.39,
                [width, width, 0.61],
                if i % 3 == 2 { teal } else { copper },
            );
        }
        for i in 0..5 {
            piece(0., 0.79, 1.25 - i as f32 * 0.59, [0.25, 0.61, 0.32], teal);
        }
        if a.warning() || (a.hp > 0 && (5.0..5.42).contains(&a.t)) {
            for i in 0..22 {
                let (x, z) = (i as f32 * std::f32::consts::TAU / 22.).sin_cos();
                let h = if a.t >= 5. { (5.42 - a.t) * 3. } else { 0.14 };
                self.actor_cube(
                    [
                        a.mark[0] + x * a.radius(),
                        a.mark[1] + h * 0.5,
                        a.mark[2] + z * a.radius(),
                    ],
                    [0.39, h, 0.39],
                    [1., 0.32, 0.07],
                    a.yaw,
                );
            }
        }
    }
    #[inline]
    fn actor_cube_sc(&mut self, center: [f32; 3], size: [f32; 3], color: [f32; 3], c: f32, s: f32) {
        let x0 = -0.5 * size[0];
        let x1 = 0.5 * size[0];
        let y0 = center[1] - 0.5 * size[1];
        let y1 = center[1] + 0.5 * size[1];
        let z0 = -0.5 * size[2];
        let z1 = 0.5 * size[2];
        let x0c = x0 * c;
        let x1c = x1 * c;
        let x0s = x0 * s;
        let x1s = x1 * s;
        let z0s = z0 * s;
        let z1s = z1 * s;
        let z0c = z0 * c;
        let z1c = z1 * c;
        let xz = [
            [center[0] + x0c + z0s, center[2] - x0s + z0c],
            [center[0] + x1c + z0s, center[2] - x1s + z0c],
            [center[0] + x0c + z1s, center[2] - x0s + z1c],
            [center[0] + x1c + z1s, center[2] - x1s + z1c],
        ];
        let pts = [
            [xz[0][0], y0, xz[0][1]],
            [xz[1][0], y0, xz[1][1]],
            [xz[0][0], y1, xz[0][1]],
            [xz[1][0], y1, xz[1][1]],
            [xz[2][0], y0, xz[2][1]],
            [xz[3][0], y0, xz[3][1]],
            [xz[2][0], y1, xz[2][1]],
            [xz[3][0], y1, xz[3][1]],
        ];
        self.ui.reserve(36);
        for face in 0..6 {
            let shade = CUBE_FACE_SHADES[face];
            let col = [color[0] * shade, color[1] * shade, color[2] * shade];
            let idx = CUBE_FACE_INDICES[face];
            let p0 = pts[idx[0]];
            let p1 = pts[idx[1]];
            let p2 = pts[idx[2]];
            let p3 = pts[idx[3]];
            self.ui.extend_from_slice(&[
                Vertex { p: p0, c: col, uv: [-1., -1.] },
                Vertex { p: p1, c: col, uv: [-1., -1.] },
                Vertex { p: p2, c: col, uv: [-1., -1.] },
                Vertex { p: p0, c: col, uv: [-1., -1.] },
                Vertex { p: p2, c: col, uv: [-1., -1.] },
                Vertex { p: p3, c: col, uv: [-1., -1.] },
            ]);
        }
    }
    fn actor_cube(&mut self, center: [f32; 3], size: [f32; 3], color: [f32; 3], yaw: f32) {
        let (s, c) = if yaw == 0. { (0., 1.) } else { yaw.sin_cos() };
        self.actor_cube_sc(center, size, color, c, s);
    }
    fn actor_body(
        &mut self,
        a: &crate::actors::Actor,
        player: [f32; 5],
        hit: f32,
        head: Option<f32>,
    ) {
        if matches!(a.kind, 7..=10) {
            let yaw = a.yaw;
            let (sn, cs) = yaw.sin_cos();
            let swing = (a.walk * 2.).sin();
            let twitch = (a.phase * 7.).sin();
            let mut part = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: [f32; 3]| {
                self.actor_cube(
                    [
                        a.pos[0] + cs * x + sn * z,
                        a.pos[1] + y,
                        a.pos[2] - sn * x + cs * z,
                    ],
                    [w, h, d],
                    if hit > 0. { [1., 0.38, 0.26] } else { c },
                    yaw,
                )
            };
            if a.kind == 10 {
                let fur = crate::addons::active().herd.tint;
                let cream = [1., 0.84, 0.55];
                let dark = [0.2, 0.1, 0.06];
                part(0., 0.89, 0.06, 0.56, 0.51, 1.06, fur);
                part(0., 1.14, -0.38, 0.33, 0.45, 0.28, fur);
                part(0., 1.38, -0.51, 0.43, 0.36, 0.51, fur);
                part(0., 1.30, -0.81, 0.28, 0.16, 0.23, cream);
                part(0., 1.33, -0.94, 0.17, 0.09, 0.05, dark);
                part(0., 1.04, 0.64, 0.15, 0.19, 0.14, cream);
                for k in [-1., 1.] {
                    part(k * 0.15, 1.42, -0.77, 0.072, 0.09, 0.035, dark);
                    part(k * 0.28, 1.50, -0.43, 0.16, 0.12, 0.12, fur);
                    if a.young == 0 {
                        part(k * 0.18, 1.65, -0.47, 0.055, 0.30, 0.06, cream);
                        part(k * 0.265, 1.69, -0.47, 0.19, 0.055, 0.06, cream);
                        part(k * 0.34, 1.76, -0.47, 0.055, 0.18, 0.06, cream);
                    }
                    for j in [-1., 1.] {
                        let z = j * 0.34 + swing * j * k * 0.11;
                        part(k * 0.193, 0.44, z, 0.13, 0.73, 0.14, fur);
                        part(k * 0.193, 0.08, z, 0.135, 0.16, 0.16, dark);
                    }
                }
            } else if a.kind == 9 {
                let coat = [0.52, 0.23, 0.105];
                let tan = [0.93, 0.76, 0.49];
                let dark = [0.17, 0.09, 0.06];
                part(0., 0.8, 0.05, 0.81, 0.7, 1.11, coat);
                part(0., 0.94, 0.15, 0.833, 0.45, 0.35, tan);
                part(0., 1.09, -0.57, 0.65, 0.56, 0.54, coat);
                part(0., 0.97, -0.88, 0.51, 0.23, 0.15, tan);
                part(0., 1.25, -0.85, 0.14, 0.21, 0.03, tan);
                part(twitch * 0.07, 0.72, 0.65, 0.075, 0.63, 0.08, dark);
                for k in [-1., 1.] {
                    part(k * 0.39, 1.23, -0.53, 0.17, 0.12, 0.14, coat);
                    part(k * 0.275, 1.41, -0.53, 0.09, 0.18, 0.12, tan);
                    part(k * 0.21, 1.17, -0.847, 0.087, 0.092, 0.025, dark);
                    part(k * 0.12, 0.98, -0.96, 0.06, 0.055, 0.02, dark);
                    for j in [-1., 1.] {
                        let z = j * 0.33 + swing * j * k * 0.09;
                        part(k * 0.26, 0.31, z, 0.19, 0.52, 0.21, tan);
                        part(k * 0.26, 0.07, z, 0.21, 0.14, 0.23, dark);
                    }
                }
            } else if a.kind == 7 {
                let f = [0.77, 0.48, 0.28];
                let cream = [1., 0.89, 0.72];
                part(0., 0.295, 0.04, 0.43, 0.35, 0.55, f);
                part(0., 0.47, -0.2, 0.38, 0.34, 0.32, f);
                part(0., 0.399, -0.378, 0.23, 0.135, 0.085, cream);
                part(0., 0.44, -0.43, 0.075, 0.06, 0.05, [0.95, 0.48, 0.44]);
                part(0., 0.34, 0.34, 0.18, 0.17, 0.18, cream);
                for s in [-1., 1.] {
                    part(
                        s * 0.11,
                        0.72,
                        -0.165,
                        0.10,
                        0.28 + 0.04 * twitch * s,
                        0.10,
                        f,
                    );
                    part(s * 0.11, 0.73, -0.22, 0.056, 0.17, 0.02, [1., 0.61, 0.51]);
                    part(
                        s * 0.129,
                        0.525,
                        -0.369,
                        0.05,
                        0.067,
                        0.025,
                        [0.11, 0.07, 0.1],
                    );
                    for j in [-1., 1.] {
                        part(
                            s * 0.135,
                            0.093 + 0.04 * (s * j * swing).max(0.),
                            j * 0.173,
                            0.135,
                            0.18,
                            0.21,
                            cream,
                        );
                    }
                }
            } else {
                let black = [0.12, 0.09, 0.22];
                let glow = [0.34, 0.92 + twitch * 0.07, 0.85];
                part(0., 0.29, 0.04, 0.65, 0.31, 0.72, black);
                part(0., 0.32, -0.37, 0.46, 0.26, 0.22, black);
                for s in [-1., 1.] {
                    part(s * 0.167, 0.465, 0.055, 0.3, 0.22, 0.67, [0.33, 0.22, 0.55]);
                    part(s * 0.17, 0.58, 0.055, 0.12, 0.024, 0.41, glow);
                    part(s * 0.14, 0.35, -0.49, 0.098, 0.083, 0.04, glow);
                    for j in -1i32..=1 {
                        let step = s * swing * if j == 0 { -1. } else { 1. };
                        part(
                            s * 0.359,
                            0.13 + 0.08 * step.max(0.),
                            j as f32 * 0.23 + 0.06 * step,
                            0.138,
                            0.26,
                            0.11,
                            black,
                        );
                    }
                }
            }
            return;
        }
        if self.assets.is_some() {
            let id = match a.kind {
                0 => 7,
                1 => 8,
                n => n as u32,
            };
            let turn = crate::actors::relative_head(
                (-(player[0] - a.pos[0])).atan2(-(player[2] - a.pos[2])),
                a.yaw,
            );
            self.asset_model(id, a.pos, a.yaw, a.walk, head.unwrap_or(turn), None, hit);
            return;
        }
        if a.kind >= 2 {
            self.new_creature(a, player, hit, head);
            return;
        }

        let yaw = a.yaw;
        let bob = (a.phase * 5.).sin() * 0.025 + if hit > 0. { 0.08 } else { 0. };
        let base = [a.pos[0], a.pos[1] + bob, a.pos[2]];
        let offset = |x: f32, y: f32, z: f32| {
            [
                base[0] + x * yaw.cos() + z * yaw.sin(),
                base[1] + y,
                base[2] - x * yaw.sin() + z * yaw.cos(),
            ]
        };
        let green = if hit > 0. {
            [0.95, 0.3, 0.25]
        } else {
            [0.26, 0.62, 0.28]
        };
        let stone = if hit > 0. {
            [0.95, 0.3, 0.25]
        } else {
            [0.47, 0.50, 0.64]
        };
        if a.kind == 0 {
            self.actor_cube(offset(0., 0.42, 0.), [0.68, 0.65, 0.62], green, yaw);
            self.actor_cube(
                offset(0., 0.84, 0.),
                [0.30, 0.25, 0.30],
                [0.75, 0.65, 0.25],
                yaw,
            );
        } else {
            self.actor_cube(offset(0., 0.48, 0.), [0.65, 0.7, 0.44], stone, yaw);
            self.actor_cube(offset(0., 1.06, 0.), [0.65, 0.50, 0.58], stone, yaw);
            for x in [-0.43, 0.43] {
                self.actor_cube(offset(x, 0.60, 0.), [0.17, 0.55, 0.25], stone, yaw);
            }
        }
        let eye_y = if a.kind == 0 { 0.52 } else { 1.12 };
        for x in [-0.15, 0.15] {
            self.actor_cube(
                offset(x, eye_y, -0.315),
                [0.14, 0.13, 0.035],
                [1., 1., 0.9],
                yaw,
            );
            self.actor_cube(
                offset(x, eye_y, -0.34),
                [0.055, 0.08, 0.025],
                if a.kind == 0 {
                    [0.05, 0.07, 0.05]
                } else {
                    [0.85, 0.12, 0.10]
                },
                yaw,
            );
            self.actor_cube(
                offset(x, 0.10, 0.),
                [0.18, 0.20, 0.29],
                if a.kind == 0 { green } else { stone },
                yaw,
            );
        }
    }
    pub unsafe fn rebuild_scene(&mut self, w: &World) -> Result<(), String> {
        for m in &mut self.chunks {
            if m.ready {
                (self.gl.BindBuffer)(0x8892, m.vbo);
                (self.gl.BufferData)(0x8892, 0, ptr::null(), 0x88e4);
            }
            m.ready = false;
            m.count = 0;
            m.water = 0;
        }
        self.dirty_meshes.fill(false);
        let px = w.player[0] as i32 / 16;
        let pz = w.player[2] as i32 / 16;
        for z in pz - 2..=pz + 2 {
            for x in px - 2..=px + 2 {
                self.rebuild(w, x, z);
            }
        }
        let e = (self.gl.GetError)();
        if e != 0 {
            return Err(format!("world rebuild GL error {e}"));
        }
        Ok(())
    }
    fn tool_bar(&mut self, x: f32, y: f32, width: f32, st: crate::bag::Stack) {
        if st.count == 0 {
            return;
        }
        if let Some(d) = crate::registry::item(st.id) {
            if d.max_wear > 0 && st.wear < d.max_wear {
                let fraction = (st.wear as f32 / d.max_wear as f32).clamp(0., 1.);
                self.rect(x, y, width, 3., [0.05; 3]);
                self.rect(x, y, width * fraction, 2., [1. - fraction, fraction, 0.]);
            }
        }
    }
    fn item_icon(&mut self, x: f32, y: f32, w: f32, h: f32, id: usize) {
        if id == 0 {
            return;
        }
        if id == 39 {
            self.rect(x + w * 0.25, y, w * 0.5, h, [0.05, 0.7, 0.3]);
            self.rect(x, y + h * 0.25, w, h * 0.5, [0.05, 0.7, 0.3]);
            self.rect(
                x + w * 0.28,
                y + h * 0.2,
                w * 0.25,
                h * 0.35,
                [0.5, 1., 0.7],
            );
            return;
        }
        let p = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        if let Some([ox, oy]) = self.sprite_uv(id as u16) {
            if self.assets.is_some() || oy >= 128. {
                for k in [0, 1, 2, 0, 2, 3] {
                    let q = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]][k];
                    self.ui.push(Vertex {
                        p: [p[k][0] / 256. - 1., 1. - p[k][1] / 192., 0.],
                        c: [1.; 3],
                        uv: [
                            (ox + 0.5 + q[0] * 15.) / 256.,
                            (oy + 0.5 + q[1] * 15.) / 128.,
                        ],
                    });
                }
                return;
            }
            if id >= 32 {
                self.rect(
                    x,
                    y,
                    w,
                    h,
                    if id == 33 {
                        [0.2, 0.5, 0.9]
                    } else {
                        [0.6, 0.65, 0.7]
                    },
                );
                return;
            }
        }
        let tile = match id {
            14 | 15 => 2,
            38 | 45 | 46 => 8,
            44 => {
                if self.assets.is_some() {
                    44
                } else {
                    13
                }
            }
            47..=60 => crate::expansion::block_tile(id as u8, 4).unwrap(),
            _ => id,
        };
        let corners = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        for k in [0, 1, 2, 0, 2, 3] {
            self.ui.push(Vertex {
                p: [p[k][0] / 256. - 1., 1. - p[k][1] / 192., 0.],
                c: if id == 14 || id == 15 {
                    COLORS[id]
                } else {
                    [1.; 3]
                },
                uv: block_uv(tile, corners[k]),
            });
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [f32; 3]) {
        let p = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        for k in [0, 1, 2, 0, 2, 3] {
            self.ui.push(Vertex {
                p: [p[k][0] / 256. - 1., 1. - p[k][1] / 192., 0.],
                c,
                uv: [-1., -1.],
            })
        }
    }
    fn text(&mut self, x: f32, y: f32, text: &str, c: [f32; 3], scale: f32) {
        for (i, ch) in text.chars().enumerate() {
            for (row, bits) in glyph(ch.to_ascii_uppercase()).iter().enumerate() {
                for col in 0..5 {
                    if bits & (1 << (4 - col)) != 0 {
                        self.rect(
                            x + (i * 6 + col) as f32 * scale,
                            y + row as f32 * scale,
                            scale,
                            scale,
                            c,
                        )
                    }
                }
            }
        }
    }
    pub unsafe fn capture(&self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let mut rgb = vec![0u8; (self.width * self.height * 4) as usize];
        (self.gl.PixelStorei)(0x0d05, 1);
        (self.gl.ReadPixels)(
            0,
            0,
            self.width,
            self.height,
            0x1908,
            0x1401,
            rgb.as_mut_ptr() as _,
        );
        let e = (self.gl.GetError)();
        if e != 0 {
            return Err(std::io::Error::other(format!("glReadPixels error {e}")));
        }
        let mut f = std::fs::File::create(path)?;
        write!(f, "P6\n{} {}\n255\n", self.width, self.height)?;
        for y in (0..self.height as usize).rev() {
            for x in 0..self.width as usize {
                let i = (y * self.width as usize + x) * 4;
                f.write_all(&rgb[i..i + 3])?
            }
        }
        Ok(())
    }
}
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for m in &self.chunks {
                (self.gl.DeleteBuffers)(1, &m.vbo)
            }
            (self.gl.DeleteBuffers)(1, &self.scratch);
            (self.gl.DeleteTextures)(1, &self.texture);
            if self.asset_texture != 0 {
                (self.gl.DeleteTextures)(1, &self.asset_texture);
            }
            (self.gl.DeleteProgram)(self.program)
        }
    }
}
unsafe fn shader(gl: &Gl, kind: u32, code: &str) -> Result<u32, String> {
    let s = (gl.CreateShader)(kind);
    let c = CString::new(code).unwrap();
    let p = c.as_ptr();
    (gl.ShaderSource)(s, 1, &p, ptr::null());
    (gl.CompileShader)(s);
    let mut ok = 0;
    (gl.GetShaderiv)(s, 0x8b81, &mut ok);
    if ok == 0 {
        let mut b = [0u8; 2048];
        (gl.GetShaderInfoLog)(s, 2048, ptr::null_mut(), b.as_mut_ptr() as _);
        return Err(String::from_utf8_lossy(&b).into_owned());
    }
    Ok(s)
}
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '.' => [0, 0, 0, 0, 0, 6, 6],
        ':' => [0, 6, 6, 0, 6, 6, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '>' => [16, 8, 4, 2, 4, 8, 16],
        '*' => [0, 21, 14, 31, 14, 21, 0],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        _ => [0; 7],
    }
}

fn block_atlas() -> Vec<u8> {
    let mut out = vec![255u8; 64 * 64 * 4];
    for y in 0..64usize {
        for x in 0..64usize {
            let id = y / 16 * 4 + x / 16;
            let px = x % 16;
            let py = y % 16;
            let n = (((px / 2) * 73) ^ ((py / 2) * 151) ^ (id * 113)) % 13;
            let mut color = COLORS[id].map(|v| v.min(1.));
            let mut shade = 0.78 + n as f32 / 80.;
            match id {
                0 => {
                    color = if py < 3 + (px * 7 % 3) {
                        COLORS[1]
                    } else {
                        COLORS[2]
                    };
                    shade = 0.90 + n as f32 / 150.;
                }
                1 => {
                    shade = if ((px / 3) * 3 + (py / 3) * 7) % 11 < 2 {
                        0.86
                    } else {
                        0.96 + n as f32 / 200.
                    };
                }
                2 => {
                    shade = if (px / 2 * 5 + py / 2 * 3) % 17 < 2 {
                        0.79
                    } else {
                        0.94 + n as f32 / 160.
                    };
                }
                3 => {
                    shade = if (px / 4 + py / 5) % 7 == 0 {
                        0.84
                    } else {
                        0.96 + n as f32 / 190.
                    };
                }
                4 => {
                    shade = if py % 4 == 0 {
                        0.75
                    } else {
                        0.9 + n as f32 / 110.
                    };
                }
                5 => {
                    shade = if px % 5 == 0 || px % 7 == 1 {
                        0.65
                    } else {
                        0.8 + n as f32 / 80.
                    };
                }
                6 => {
                    shade = if (px / 3 * 7 + py / 3 * 13) % 19 < 4 {
                        0.75
                    } else {
                        0.98 + n as f32 / 160.
                    };
                }
                7 => {
                    shade = if py % 8 == 0 || (px + (py / 8) % 2 * 8) % 16 == 0 {
                        0.3
                    } else {
                        0.85 + n as f32 / 90.
                    };
                }
                8 | 9 => {
                    shade = if py % 5 == 0 {
                        0.65
                    } else if px % 8 == 0 {
                        0.65
                    } else {
                        0.85 + n as f32 / 100.
                    };
                }
                10 => {
                    shade = if px < 2 || py < 2 || px > 13 || py > 13 {
                        0.4
                    } else {
                        1.
                    };
                }
                11 => {
                    shade = if px == 0 || py == 0 {
                        0.45
                    } else {
                        0.9 + n as f32 / 100.
                    };
                }
                12 => {
                    shade = if py % 8 == 0 || (px + (py / 8) % 2 * 4) % 8 == 0 {
                        0.65
                    } else {
                        0.8 + n as f32 / 80.
                    };
                }
                13 => {
                    shade = if ((px as i32 - 5).pow(2) + (py as i32 - 5).pow(2) < 8)
                        || ((px as i32 - 12).pow(2) + (py as i32 - 11).pow(2) < 10)
                    {
                        0.12
                    } else {
                        0.85 + n as f32 / 90.
                    };
                    color = [0.55, 0.55, 0.57];
                }
                14 => {
                    color = COLORS[5];
                    let d = ((px as i32 - 8).abs().max((py as i32 - 8).abs())) as usize;
                    shade = if d % 3 == 0 { 0.42 } else { 1.05 };
                }
                15 => {
                    color = COLORS[9];
                    shade = if px == 1 || py == 1 || px == 14 || py == 14 || px == 7 || py == 7 {
                        0.3
                    } else {
                        1.05
                    };
                }
                _ => {}
            }
            let i = (y * 64 + x) * 4;
            for c in 0..3 {
                out[i + c] = (color[c] * shade * 255.).clamp(0., 255.) as u8;
            }
        }
    }
    out
}
pub fn texture_self_test() {
    let a = atlas(&crate::skin::Skin::builtin(0));
    assert_eq!(a.len(), 256 * 256 * 4);
    assert_ne!(&a[0..64], &a[16 * 4..32 * 4]);
    assert!(a.chunks_exact(4).any(|p| p[3] == 0));
    println!("BRICKRUST_COLORED_FACE_ATLAS_128K_CUTOUT_PASS");
}

fn atlas(skin: &crate::skin::Skin) -> Vec<u8> {
    let mut out = vec![0u8; 256 * 256 * 4];
    for slot in 0..8usize {
        let image = if slot == 0 {
            block_atlas()
        } else if slot == 1 {
            skin.pixels.clone()
        } else {
            if slot == 7 {
                object_atlas()
            } else {
                crate::skin::Skin::builtin(match slot {
                    2 => 4,
                    3 => 3,
                    4 => 5,
                    5 => 6,
                    6 => 7,
                    _ => 2,
                })
                .pixels
            }
        };
        let ox = slot % 4 * 64;
        let oy = slot / 4 * 64;
        for y in 0..64 {
            out[((y + oy) * 256 + ox) * 4..((y + oy) * 256 + ox + 64) * 4]
                .copy_from_slice(&image[y * 64 * 4..(y + 1) * 64 * 4]);
        }
    }
    crate::expansion::fallback_atlas(&mut out);
    crate::frontier::original_icons(&mut out);
    crate::frontier::paint(&mut out);
    out
}
impl Renderer {
    pub unsafe fn set_skin(&mut self, skin: &crate::skin::Skin) {
        self.player_skin = skin.clone();
        let mut pixels = atlas(skin);
        if let Some(pack) = self.assets.as_mut() {
            pack.skin(skin);
            pack.patch(&mut pixels);
            if let Some(extra) = &self.expansion_pixels {
                pixels[256 * 128 * 4..].copy_from_slice(&extra[..256 * 128 * 4]);
                for variant in 0..3 {
                    let sx = (9 + variant) % 4 * 128;
                    let sy = (9 + variant) / 4 * 128;
                    for y in 0..64 {
                        let a = (y * 64) * 4 + 256 * 128 * 4 + variant * 64 * 64 * 4;
                        let b = ((sy + y) * 512 + sx) * 4;
                        pack.atlas[b..b + 256].copy_from_slice(&extra[a..a + 256]);
                    }
                }
            }
            let (holes, source_holes) = crate::render_policy::leaf_mask(&mut pixels);
            println!(
                "V021_LEAF_CUTOUT holes={} source_holes={} total=256",
                holes, source_holes
            );
            (self.gl.BindTexture)(0x0de1, self.asset_texture);
            (self.gl.TexImage2D)(
                0x0de1,
                0,
                0x1908,
                512,
                512,
                0,
                0x1908,
                0x1401,
                pack.atlas.as_ptr() as _,
            );
        }
        crate::frontier::paint(&mut pixels);
        crate::realms::paint(&mut pixels);
        crate::gear::paint(&mut pixels);
        crate::village::paint(&mut pixels);
        crate::wilds::paint(&mut pixels);
        crate::homestead::paint(&mut pixels);
        crate::addons::paint(&mut pixels);
        crate::gates::paint(&mut pixels);
        crate::forge::paint(&mut pixels);
        crate::enchant::paint(&mut pixels);
        crate::redstone::paint(&mut pixels);
        crate::alchemy::paint(&mut pixels);
        crate::art_pack::paint(&mut pixels);
        crate::automation::paint(&mut pixels);
        crate::transport_env::paint(&mut pixels);
        crate::nether_combat::paint(&mut pixels);
        self.water_frame = usize::MAX;
        (self.gl.BindTexture)(0x0de1, self.texture);
        (self.gl.TexImage2D)(
            0x0de1,
            0,
            0x1908,
            256,
            512,
            0,
            0x1908,
            0x1401,
            pixels.as_ptr() as _,
        );
    }
    fn skin_rect(&mut self, x: f32, y: f32, w: f32, h: f32, u: f32, v: f32, tw: f32, th: f32) {
        let p = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        let t = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        for k in [0, 1, 2, 0, 2, 3] {
            self.ui.push(Vertex {
                p: [p[k][0] / 256. - 1., 1. - p[k][1] / 192., 0.],
                c: [1.; 3],
                uv: [
                    (64. + u + 0.5 + t[k][0] * (tw - 1.)) / 256.,
                    (v + 0.5 + t[k][1] * (th - 1.)) / 128.,
                ],
            });
        }
    }

    fn front_page(&mut self, ui: &UiState) {
        use crate::lobby::{Lobby, Page, INFO, STYLES};
        let state = ui.front;
        self.ui.clear();
        let gold = [1., 0.8, 0.36];
        let mint = [0.49, 0.93, 0.78];
        let light = [0.94, 0.97, 0.9];
        let dim = [0.63, 0.77, 0.78];
        let ink = [0.055, 0.12, 0.16];
        for i in 0..24 {
            let t = i as f32 / 24.;
            self.rect(
                0.,
                i as f32 * 12.,
                512.,
                12.,
                [0.09 + 0.79 * t * t, 0.22 + 0.48 * t, 0.37 + 0.12 * t],
            );
        }
        for i in 0..36 {
            let x = ((i * 137 + 53) % 510) as f32;
            let y = ((i * i * 13 + 12) % 102) as f32;
            self.rect(x, y, 2., 2., [0.72, 0.82, 0.79]);
        }
        self.rect(403., 53., 46., 46., [1., 0.89, 0.57]);
        self.rect(380., 88., 42., 4., [1., 0.83, 0.6]);
        self.rect(369., 92., 24., 4., [1., 0.83, 0.6]);
        for i in 0i32..64 {
            let h = ((i - 48).abs() * 6)
                .min((i - 61).abs() * 5 + 24)
                .min((i - 37).abs() * 4 + 15)
                .min(65);
            let y = (108 + h) as f32;
            self.rect(
                (i * 8) as f32,
                y,
                8.,
                240. - y,
                if i <= 48 {
                    [0.29, 0.44, 0.53]
                } else {
                    [0.21, 0.35, 0.43]
                },
            );
            if h <= 15 {
                self.rect((i * 8) as f32, y, 8., 9., [0.82, 0.88, 0.84]);
            }
        }
        self.rect(0., 226., 512., 158., [0.11, 0.39, 0.44]);
        for i in 0..35 {
            self.rect(
                ((71 * i) % 500) as f32,
                227. + ((13 * i) % 38) as f32,
                13.,
                2.,
                [0.27, 0.54, 0.55],
            )
        }
        for (x, y, h) in [
            (314., 245., 9.),
            (350., 220., 7.),
            (480., 250., 10.),
            (506., 238., 8.),
            (450., 220., 5.),
            (12., 240., 9.),
        ] {
            self.rect(x - 4., y - h * 4., 8., h * 5., [0.26, 0.19, 0.14]);
            for i in 0..4 {
                let s = (3. - i as f32 * 0.62) * h;
                self.rect(
                    x - s,
                    y - h * (3. + 1.7 * i as f32),
                    2. * s,
                    h * 1.8,
                    [0.06, 0.23 + 0.025 * i as f32, 0.24],
                );
            }
        }
        self.rect(0., 275., 512., 109., [0.055, 0.16, 0.15]);
        self.rect(302., 265., 215., 10., [0.22, 0.44, 0.26]);
        self.rect(352., 256., 105., 10., [0.49, 0.66, 0.32]);
        self.rect(371., 257., 70., 6., [0.18, 0.32, 0.2]);
        self.preview_skin(405., 130.);
        let name = ui.skins[state.skin]
            .0
            .trim_start_matches("Bedrock")
            .chars()
            .take(18)
            .collect::<String>();
        self.text(405. - name.len() as f32 * 3.55, 285., &name, light, 1.2);
        self.text(26., 21., "BRICKRUST", ink, 4.4);
        self.text(24., 18., "BRICKRUST", light, 4.4);
        self.text(26., 60., "0.44   /   NETHER", gold, 1.35);
        self.rect(18., 86., 297., 239., ink);
        self.rect(18., 86., 297., 3., mint);
        let mut rows: Vec<String> = Vec::new();
        let mut active = state.row;
        let (heading, note) = match state.page {
            Page::Home => {
                rows = vec![
                    state
                        .current
                        .map_or("CONTINUE".into(), |k| format!("CONTINUE   W{}", k % 3 + 1)),
                    "CREATE WORLD".into(),
                    "MY WORLDS".into(),
                    "CHANGE SKIN".into(),
                    "EXIT TO STOCK OS".into(),
                ];
                ("PLAY", "A CHOOSE   D-PAD OR STICK TO MOVE")
            }
            Page::Library => {
                for i in 0..3 {
                    rows.push(state.last[i].map(Lobby::label).unwrap_or_else(|| {
                        format!(
                            "W{}  {}",
                            i + 1,
                            if state.free[i] {
                                "EMPTY / NEW"
                            } else {
                                "RESERVED"
                            }
                        )
                    }))
                }
                ("MY WORLDS", "A OPEN OR CREATE   B BACK")
            }
            Page::Setup => {
                rows = vec![
                    format!("SLOT       WORLD {}", state.index + 1),
                    format!(
                        "MODE       {}",
                        if state.creative {
                            "CREATIVE"
                        } else {
                            "SURVIVAL"
                        }
                    ),
                    format!("TERRAIN    {}", STYLES[state.style]),
                    if state.style == 0 {
                        format!("SEED {:06}  +{}", state.seed, 10u64.pow(state.power))
                    } else {
                        "SEED       PRESET".into()
                    },
                    "CREATE AND PLAY".into(),
                ];
                (
                    "NEW WORLD   /   512 X 512",
                    if state.row == 3 && state.style == 0 {
                        "L R STEP   LEFT RIGHT EDIT   A RANDOM"
                    } else {
                        "LEFT RIGHT CHANGE    A SELECT    B BACK"
                    },
                )
            }
            Page::Skins => {
                let start = state.skin.saturating_sub(4);
                rows = ui
                    .skins
                    .iter()
                    .skip(start)
                    .take(5)
                    .filter(|(s, _)| s != "No skin")
                    .map(|(s, _)| s.trim_start_matches("Bedrock").chars().take(22).collect())
                    .collect();
                active = state.skin - start;
                if rows.is_empty() {
                    ("NO SKINS IN DATA/SKINS", "B BACK")
                } else {
                    ("WARDROBE", "UP DOWN PREVIEW    A APPLY    B BACK")
                }
            }
            Page::Loading => ("LOADING WORLD", "PLEASE WAIT   /   KEEP THE CARD INSERTED"),
        };
        self.text(33., 101., heading, mint, 1.45);
        for (i, s) in rows.iter().enumerate() {
            let y = 127. + i as f32 * 33.;
            let selected = i == active;
            self.rect(
                30.,
                y,
                273.,
                29.,
                if selected {
                    [0.15, 0.38, 0.36]
                } else {
                    [0.09, 0.19, 0.23]
                },
            );
            if selected {
                self.rect(30., y, 4., 29., gold)
            }
            self.text(
                43.,
                y + 8.,
                s,
                if state.page == Page::Home && i == 0 && state.current.is_none() {
                    [0.44, 0.54, 0.55]
                } else if selected {
                    gold
                } else {
                    light
                },
                1.48,
            );
        }
        if state.page == Page::Setup {
            self.text(34., 299., INFO[state.style], dim, 1.14)
        }
        if state.page == Page::Home {
            self.text(
                34.,
                299.,
                &format!(
                    "{} OF 3 WORLD SLOTS FREE",
                    state.free.iter().filter(|b| **b).count()
                ),
                dim,
                1.12,
            )
        }
        if state.page == Page::Loading {
            self.text(34., 175., "PREPARING TERRAIN...", gold, 1.45)
        }
        self.rect(0., 337., 512., 47., [0.035, 0.084, 0.11]);
        self.text(
            24.,
            353.,
            if state.error.is_empty() {
                note
            } else {
                state.error
            },
            if state.error.is_empty() { light } else { gold },
            1.52,
        );
    }
    fn inset37(&mut self, x: f32, y: f32, w: f32, h: f32, fill: [f32; 3]) {
        self.rect(x, y, w, h, [0.23; 3]);
        self.rect(x + 2., y + 2., w - 2., h - 2., [0.99; 3]);
        self.rect(x + 2., y + 2., w - 4., h - 4., fill);
    }
    fn frame37(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x - 3., y, w + 6., h, [0.03; 3]);
        self.rect(x, y - 3., w, h + 6., [0.03; 3]);
        self.rect(x, y, w, h, [0.31; 3]);
        self.rect(x, y, w - 4., h - 4., [1.; 3]);
        self.rect(x + 4., y + 4., w - 8., h - 8., [0.77; 3]);
    }
    fn slot37(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        st: crate::bag::Stack,
        focus: bool,
        base: [f32; 3],
    ) {
        self.inset37(
            x,
            y,
            size,
            size,
            if focus { [0.33, 0.68, 0.31] } else { base },
        );
        if focus {
            let gold = [1., 0.91, 0.44];
            for d in [0., size - 2.] {
                self.rect(x + d, y, 2., size, gold);
                self.rect(x, y + d, size, 2., gold);
            }
        }
        if st.count == 0 {
            return;
        }
        self.item_icon(x + 4., y + 4., size - 8., size - 8., st.id as usize);
        if st.wear > 0 {
            self.tool_bar(x + 5., y + size - 7., size - 10., st)
        } else if st.count > 1 {
            let n = st.count.to_string();
            let sc = if size >= 32. { 1.34 } else { 1.0 };
            let a = x + size - 2. - n.len() as f32 * 6. * sc;
            let b = y + size - 2. - 8. * sc;
            self.text(a + 1., b + 1., &n, [0.07; 3], sc);
            self.text(a, b, &n, [1.; 3], sc);
        }
    }
    fn gear_hint37(&mut self, x: f32, y: f32, idx: usize) {
        let rows: [[u16; 10]; 5] = [
            [252, 258, 513, 513, 513, 609, 33, 258, 132, 120],
            [390, 633, 513, 771, 258, 258, 258, 258, 258, 252],
            [510, 258, 258, 258, 306, 306, 306, 306, 306, 462],
            [204, 204, 204, 204, 204, 204, 462, 513, 561, 462],
            [1023, 513, 513, 513, 513, 258, 258, 132, 72, 48],
        ];
        for (j, bits) in rows[idx].iter().enumerate() {
            for i in 0..10 {
                if bits & (1 << i) != 0 {
                    self.rect(
                        x + 8. + 2. * i as f32,
                        y + 8. + 2. * j as f32,
                        2.,
                        2.,
                        [0.20; 3],
                    );
                }
            }
        }
    }
    fn arrow37(&mut self, x: f32, y: f32) {
        let c = [0.50; 3];
        self.rect(x, y - 3., 16., 6., c);
        for j in 0..6 {
            let size = 12. - j as f32 * 2.;
            self.rect(x + 13. + j as f32, y - size, 1., size * 2., c);
        }
    }
    fn board37(&mut self, w: &World, focus: usize, from_grid: bool) {
        use crate::layout::{allowed, center};
        let width = w.grid_width();
        let ink = [0.25; 3];
        self.frame37(83., 9., 350., 332.);
        self.inset37(131., 21., 108., 144., [0.; 3]);
        self.preview_skin(185., 29.);
        for (k, st) in w.gear.worn.iter().enumerate() {
            if st.count == 0 {
                continue;
            }
            let metal = crate::gear::METAL[crate::gear::material(*st)];
            let dark = metal.map(|x| x * 0.69);
            let shine = metal.map(|x| (x * 1.32).min(1.));
            match k {
                0 => {
                    self.rect(167., 27., 36., 11., metal);
                    self.rect(167., 27., 36., 3., shine);
                    for x in [167., 199.] {
                        self.rect(x, 35., 4., 20., dark);
                    }
                }
                1 => {
                    self.rect(168., 61., 34., 46., metal);
                    self.rect(177., 61., 16., 7., dark);
                    self.rect(172., 73., 26., 3., shine);
                    self.rect(168., 100., 34., 6., dark);
                    for x in [153., 201.] {
                        self.rect(x, 60., 16., 17., metal);
                        self.rect(x, 60., 16., 3., shine);
                    }
                }
                2 => {
                    self.rect(169., 109., 32., 6., dark);
                    for x in [169., 186.] {
                        self.rect(x, 115., 15., 23., metal);
                        self.rect(x, 131., 15., 4., dark);
                    }
                }
                3 => {
                    for x in [168., 186.] {
                        self.rect(x, 139., 16., 18., metal);
                        self.rect(x, 154., 16., 4., dark);
                    }
                }
                _ => {
                    self.rect(198., 79., 26., 39., [0.58; 3]);
                    self.rect(201., 82., 20., 33., [0.43, 0.24, 0.13]);
                    self.rect(201., 94., 20., 5., [0.73; 3]);
                }
            }
        }
        self.text(
            if width == 3 { 257. } else { 273. },
            24.,
            if width == 3 { "TABLE 3X3" } else { "CRAFTING" },
            ink,
            1.75,
        );
        self.arrow37(
            if width == 3 { 365. } else { 349. },
            if width == 3 { 91. } else { 78. },
        );
        let mut current = crate::bag::Stack::default();
        for i in 0..=50 {
            if !allowed(i, width) {
                continue;
            }
            let (px, py) = center(i, width);
            let size = if width == 3 && (41..50).contains(&i) {
                30.
            } else {
                36.
            };
            let (x, y) = (px as f32 - size / 2., py as f32 - size / 2.);
            let st = match i {
                0..=35 => w.bag.slots[i],
                36..=40 => w.gear.worn[i - 36],
                41..=49 => w.grid.cells[i - 41],
                _ => w.grid.output(width).unwrap_or_default(),
            };
            if i == focus {
                current = st
            }
            self.slot37(x, y, size, st, i == focus, [0.55; 3]);
            if (36..=40).contains(&i) && st.count == 0 {
                self.gear_hint37(x, y, i - 36);
            }
            if i < 9 && i == w.bag.hotbar as usize {
                self.rect(x + 3., y + 37., 30., 2., [0.16, 0.40, 0.22]);
            }
        }
        if width == 2 {
            self.text(
                287.,
                137.,
                &format!(
                    "ARM {}   XP {}",
                    w.gear.armor().saturating_add(crate::enchant::armor_bonus(w)),
                    w.gear.xp
                ),
                ink,
                1.1,
            );
        }
        let focused_enc = if focus < 36 && current.count > 0 {
            w.enchants.slots[focus]
        } else if (36..41).contains(&focus) && current.count > 0 {
            w.enchants.worn[focus - 36]
        } else {
            crate::enchant::Enchant::default()
        };
        let name = if current.count > 0 {
            if focused_enc.is_some() {
                format!(
                    "{} X{}  {}",
                    crate::bag::name(current.id),
                    current.count,
                    focused_enc.label()
                )
            } else {
                format!("{} X{}", crate::bag::name(current.id), current.count)
            }
        } else if focus == 50 {
            "RESULT".into()
        } else if focus >= 41 {
            "INGREDIENT".into()
        } else if focus >= 36 {
            crate::gear::LABELS[focus - 36].into()
        } else {
            format!("SLOT {}   /   36", focus + 1)
        };
        self.rect(54., 347., 404., 34., [0.045, 0.07, 0.08]);
        self.text(65., 351., &name, [1., 0.88, 0.5], 1.12);
        let held = w.bag.cursor;
        if held.count > 0 {
            self.item_icon(255., 348., 16., 16., held.id as usize);
            self.text(
                275.,
                351.,
                &format!("{} X{}", crate::bag::name(held.id), held.count),
                [1.; 3],
                1.,
            );
        } else {
            self.text(
                331.,
                351.,
                if width == 3 {
                    "TABLE IN RANGE"
                } else {
                    "PERSONAL GRID"
                },
                [0.63, 0.95, 0.82],
                1.,
            );
        }
        let hint = if focus == 50 {
            "A TAKE    R1 SEND TO BAG    Y PACK    L1 BOOK"
        } else if focus >= 41 || from_grid {
            "A STACK   X ONE   L1 BOOK   Y PACK   B BACK"
        } else if focus >= 36 {
            "A REMOVE    R1 REPAIR 5 XP    B CLOSE"
        } else if (141..=153).contains(&current.id) {
            "Y EQUIP   A MOVE   R1 REPAIR 5 XP   B CLOSE"
        } else if w.creative {
            "A MOVE   X HALF   Y QUICK   L1 ITEMS   B CLOSE"
        } else {
            "A MOVE   X HALF   Y QUICK   L1 GRID   B CLOSE"
        };
        self.text(65., 367., hint, [0.94; 3], 1.06);
    }
    fn book37(&mut self, w: &World, ui: &UiState) {
        let b = ui.browser;
        let ink = [0.18; 3];
        self.frame37(23., 41., 466., 299.);
        let stack = |idx: usize| match RECIPES[idx].output {
            crate::content::Output::Item(id, count) => crate::bag::Stack {
                id: id as u16,
                count,
                wear: 0,
            },
            crate::content::Output::Tool(k) => crate::bag::Stack {
                id: 240 + k as u16,
                count: 1,
                wear: 0,
            },
            crate::content::Output::Heal(_) => crate::bag::Stack {
                id: 15,
                count: 1,
                wear: 0,
            },
        };
        self.text(
            37.,
            55.,
            &format!(
                "{}   {}/{}",
                if b.ready { "READY" } else { "RECIPES" },
                if b.rows.is_empty() { 0 } else { ui.cursor + 1 },
                b.rows.len()
            ),
            ink,
            1.28,
        );
        let start = ui.cursor / 30 * 30;
        for (j, &idx) in b.rows.iter().skip(start).take(30).enumerate() {
            let enabled = w.craft_ready(idx).is_ok();
            self.slot37(
                37. + (j % 5) as f32 * 37.,
                78. + (j / 5) as f32 * 37.,
                37.,
                stack(idx),
                start + j == ui.cursor,
                if enabled {
                    [0.53, 0.60, 0.53]
                } else {
                    [0.59, 0.36, 0.35]
                },
            );
        }
        self.text(37., 311., &format!("FIND  {}", b.query), ink, 1.07);
        if let Some(&idx) = b.rows.get(ui.cursor) {
            let recipe = &RECIPES[idx];
            self.text(246., 55., recipe.name, ink, 1.22);
            self.text(
                247.,
                81.,
                if recipe.bench {
                    "WORKBENCH"
                } else {
                    "MATERIALS"
                },
                ink,
                1.03,
            );
            for i in 0..9 {
                let st = if let Some(&(id, count)) = recipe.cost.get(i) {
                    crate::bag::Stack {
                        id: id as u16,
                        count,
                        wear: 0,
                    }
                } else {
                    Default::default()
                };
                let have = if w.bag.enabled {
                    w.bag.total(st.id)
                } else {
                    w.inventory.get(st.id as usize).copied().unwrap_or(0)
                };
                self.slot37(
                    248. + (i % 3) as f32 * 33.,
                    98. + (i / 3) as f32 * 33.,
                    33.,
                    st,
                    false,
                    if have < st.count {
                        [0.61, 0.35, 0.33]
                    } else {
                        [0.53; 3]
                    },
                );
            }
            self.arrow37(361., 147.);
            self.slot37(399., 124., 46., stack(idx), false, [0.45, 0.56, 0.48]);
            for (i, &(id, count)) in recipe.cost.iter().take(5).enumerate() {
                let have = if w.bag.enabled {
                    w.bag.total(id as u16)
                } else {
                    w.inventory.get(id as usize).copied().unwrap_or(0)
                };
                self.text(
                    249.,
                    208. + i as f32 * 16.,
                    &format!("{}   {}/{}", crate::bag::name(id as u16), have, count),
                    if have >= count {
                        [0.06, 0.32, 0.17]
                    } else {
                        [0.53, 0.08, 0.04]
                    },
                    1.04,
                );
            }
            self.text(
                247.,
                303.,
                w.craft_ready(idx).err().unwrap_or("A  CRAFT ONE"),
                ink,
                1.01,
            );
        } else {
            self.text(245., 114., "NO MATCHES", ink, 1.14);
        }
        self.rect(22., 347., 468., 22., [0.05, 0.08, 0.09]);
        self.text(
            35.,
            354.,
            "L1 FILTER    Y FIND    A CRAFT    R1 BATCH    X BAG    B CLOSE",
            [1.; 3],
            1.07,
        );
    }
    fn chest37(&mut self, w: &World, ui: &UiState) {
        let Some(slots) = w.container_slots(ui.object) else {
            return;
        };
        let n = slots.len();
        let size = if n > 27 { 28. } else { 36. };
        let left = (512. - size * 9.) / 2.;
        let x = left - 12.;
        self.frame37(x, 13., size * 9. + 24., 326.);
        let ink = [0.22; 3];
        self.text(
            left,
            24.,
            if n > 27 { "LARGE CHEST" } else { "CHEST" },
            ink,
            1.25,
        );
        for (i, &st) in slots.iter().enumerate() {
            self.slot37(
                left + (i % 9) as f32 * size,
                40. + (i / 9) as f32 * size,
                size,
                st,
                i == ui.cursor,
                [0.55; 3],
            );
        }
        let y = if n > 27 { 224. } else { 171. };
        self.text(left, y - 14., "INVENTORY", ink, 1.1);
        for i in 0..36 {
            self.slot37(
                left + (i % 9) as f32 * size,
                y + crate::layout::row(i) as f32 * size + if i < 9 { 5. } else { 0. },
                size,
                w.bag.slots[i],
                ui.cursor == n + i,
                [0.55; 3],
            );
        }
        let held = if w.bag.cursor.count > 0 {
            w.bag.cursor
        } else if ui.cursor < n {
            slots[ui.cursor]
        } else {
            w.bag.slots[(ui.cursor - n).min(35)]
        };
        self.rect(40., 345., 432., 36., [0.04, 0.08, 0.09]);
        self.text(
            57.,
            350.,
            &format!(
                "{} {}  X{}",
                if w.bag.cursor.count > 0 {
                    "HELD"
                } else {
                    "SLOT"
                },
                if held.count == 0 {
                    "EMPTY"
                } else {
                    crate::bag::name(held.id)
                },
                held.count
            ),
            [1., 0.85, 0.54],
            1.07,
        );
        self.text(
            57.,
            367.,
            "A MOVE   X HALF   R1 QUICK   Y SORT   L1 STORE   B BACK",
            [1.; 3],
            1.08,
        );
    }

    fn preview_skin(&mut self, x: f32, y: f32) {
        let arm = if self.player_skin.slim { 3. } else { 4. };
        for (u, v, px, py, w, h) in [
            (8., 8., -16., 0., 8., 8.),
            (20., 20., -16., 32., 8., 12.),
            (44., 20., -16. - arm * 4., 32., arm, 12.),
            (36., 52., 16., 32., arm, 12.),
            (4., 20., -16., 80., 4., 12.),
            (20., 52., 0., 80., 4., 12.),
            (40., 8., -16., 0., 8., 8.),
            (20., 36., -16., 32., 8., 12.),
            (44., 36., -16. - arm * 4., 32., arm, 12.),
            (52., 52., 16., 32., arm, 12.),
            (4., 36., -16., 80., 4., 12.),
            (4., 52., 0., 80., 4., 12.),
        ] {
            self.skin_rect(x + px, y + py, w * 4., h * 4., u, v, w, h);
        }
    }
    fn rig_box(
        &mut self,
        a: &crate::actors::Actor,
        center: [f32; 3],
        size: [f32; 3],
        uv: [f32; 2],
        dims: [f32; 3],
        slot: usize,
        angle: f32,
        pivot: f32,
        yaw: f32,
        tint: [f32; 3],
    ) {
        let [w, h, d] = dims;
        let rects = [
            [uv[0] + d + w, uv[1] + d, d, h],
            [uv[0], uv[1] + d, d, h],
            [uv[0] + d, uv[1], w, d],
            [uv[0] + d + w, uv[1], w, d],
            [uv[0] + 2. * d + w, uv[1] + d, w, h],
            [uv[0] + d, uv[1] + d, w, h],
        ];
        for (face, corners) in FACES.iter().enumerate() {
            let shade = [0.82, 0.72, 1., 0.55, 0.88, 0.7][face];
            let rect = rects[face];
            for k in [0, 1, 2, 0, 2, 3] {
                let q = corners[k];
                let mut p = [
                    center[0] + (q[0] - 0.5) * size[0],
                    center[1] + (q[1] - 0.5) * size[1],
                    center[2] + (q[2] - 0.5) * size[2],
                ];
                let yy = p[1] - pivot;
                let zz = p[2];
                p[1] = pivot + yy * angle.cos() - zz * angle.sin();
                p[2] = yy * angle.sin() + zz * angle.cos();
                let c = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                self.ui.push(Vertex {
                    p: [
                        a.pos[0] + p[0] * yaw.cos() + p[2] * yaw.sin(),
                        a.pos[1] + p[1],
                        a.pos[2] - p[0] * yaw.sin() + p[2] * yaw.cos(),
                    ],
                    c: tint.map(|v| v * shade),
                    uv: [
                        ((slot % 4 * 64) as f32 + rect[0] + 0.5 + c[0] * (rect[2] - 1.)) / 256.,
                        ((slot / 4 * 64) as f32 + rect[1] + 0.5 + c[1] * (rect[3] - 1.)) / 128.,
                    ],
                });
            }
        }
    }
    fn new_creature(
        &mut self,
        a: &crate::actors::Actor,
        player: [f32; 5],
        hit: f32,
        head: Option<f32>,
    ) {
        let yaw = a.yaw;
        let gait = a.walk.sin() * 0.55;
        let tint = if hit > 0. { [1., 0.35, 0.3] } else { [1.; 3] };
        let slot = match a.kind {
            2 => 2,
            3 => 3,
            4 => 4,
            5 => 5,
            _ => 6,
        };
        if a.kind <= 3 {
            let look = (-(player[0] - a.pos[0])).atan2(-(player[2] - a.pos[2]));
            let turn = head
                .unwrap_or_else(|| crate::actors::relative_head(look, yaw))
                .clamp(-0.65, 0.65);
            self.rig_box(
                a,
                [0., 1.55, 0.],
                [0.45; 3],
                [0., 0.],
                [8.; 3],
                slot,
                0.,
                0.,
                yaw + turn,
                tint,
            );
            self.rig_box(
                a,
                [0., 1.0, 0.],
                [0.45, 0.675, 0.225],
                [16., 16.],
                [8., 12., 4.],
                slot,
                0.,
                0.,
                yaw,
                tint,
            );
            for (i, x) in [-0.1125, 0.1125].iter().enumerate() {
                self.rig_box(
                    a,
                    [*x, 0.3375, 0.],
                    [0.225, 0.675, 0.225],
                    if i == 0 { [0., 16.] } else { [16., 48.] },
                    [4., 12., 4.],
                    slot,
                    if i == 0 { gait } else { -gait },
                    0.675,
                    yaw,
                    tint,
                );
            }
            if a.kind == 2 {
                let cloth = match self.villager_variant {
                    1 => [1., 0.72, 0.55],
                    2 => [0.54, 0.96, 0.88],
                    3 => [0.74, 0.66, 1.],
                    4 => [1., 0.8, 0.53],
                    5 => [0.73, 0.8, 0.95],
                    6 => [0.44, 0.97, 0.61],
                    _ => [1.; 3],
                };
                let robe = std::array::from_fn(|i| cloth[i] * tint[i]);
                self.rig_box(
                    a,
                    [0., 0.78, 0.],
                    [0.49, 0.53, 0.285],
                    [16., 16.],
                    [8., 12., 4.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    robe,
                );
                for x in [-0.292, 0.292] {
                    self.rig_box(
                        a,
                        [x, 1.15, -0.08],
                        [0.17, 0.35, 0.21],
                        [16., 16.],
                        [8., 12., 4.],
                        slot,
                        0.48,
                        1.3,
                        yaw,
                        robe,
                    );
                }
                self.rig_box(
                    a,
                    [0., 1.032, -0.236],
                    [0.71, 0.175, 0.17],
                    [16., 16.],
                    [8., 12., 4.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    robe,
                );
                self.rig_box(
                    a,
                    [0., 1.04, -0.267],
                    [0.16, 0.145, 0.147],
                    [40., 16.],
                    [4., 12., 4.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    tint,
                );
                self.rig_box(
                    a,
                    [-0.274 * turn.sin(), 1.446, -0.274 * turn.cos()],
                    [0.105, 0.19, 0.124],
                    [8., 8.],
                    [2., 4., 2.],
                    slot,
                    0.,
                    0.,
                    yaw + turn,
                    tint,
                );
            } else {
                for (i, x) in [-0.3375, 0.3375].iter().enumerate() {
                    let angle = if a.cooldown > 0.8 {
                        1.66
                    } else {
                        1.32 + if i == 0 { gait * 0.18 } else { -gait * 0.18 }
                    };
                    self.rig_box(
                        a,
                        [*x, 1., 0.],
                        [0.215, 0.675, 0.215],
                        if i == 0 { [40., 16.] } else { [32., 48.] },
                        [4., 12., 4.],
                        slot,
                        angle,
                        1.31,
                        yaw,
                        tint,
                    );
                }
            }
        } else {
            let chicken = a.kind == 6;
            let height = if chicken {
                0.48
            } else if a.kind == 5 {
                0.56
            } else {
                0.82
            };
            let body = if chicken {
                [0.35, 0.4, 0.46]
            } else {
                [0.6, 0.55, 0.95]
            };
            self.rig_box(
                a,
                [0., height, 0.],
                body,
                [16., 16.],
                [8., 12., 4.],
                slot,
                0.,
                0.,
                yaw,
                tint,
            );
            self.rig_box(
                a,
                [0., height + 0.2, if chicken { -0.24 } else { -0.6 }],
                if chicken {
                    [0.25, 0.3, 0.25]
                } else {
                    [0.4, 0.4, 0.4]
                },
                [0., 0.],
                [8.; 3],
                slot,
                0.,
                0.,
                yaw,
                tint,
            );
            for i in 0..if chicken { 2 } else { 4 } {
                let x = if i % 2 == 0 { -1. } else { 1. } * if chicken { 0.092 } else { 0.2 };
                let z = if chicken {
                    0.
                } else if i < 2 {
                    -0.3
                } else {
                    0.3
                };
                self.rig_box(
                    a,
                    [x, 0.2, z],
                    [if chicken { 0.08 } else { 0.14 }, 0.4, 0.14],
                    [0., 16.],
                    [4., 12., 4.],
                    slot,
                    if i % 2 == 0 { gait } else { -gait },
                    0.4,
                    yaw,
                    tint,
                );
            }
            if a.kind == 5 {
                self.rig_box(
                    a,
                    [0., height + 0.15, -0.85],
                    [0.25, 0.15, 0.13],
                    [0., 0.],
                    [2., 2., 2.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    [1., 0.8, 0.8],
                );
            }
            if chicken {
                self.rig_box(
                    a,
                    [0., height + 0.19, -0.41],
                    [0.17, 0.08, 0.12],
                    [0., 0.],
                    [2., 2., 2.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    [1., 0.75, 0.15],
                );
                self.rig_box(
                    a,
                    [0., height + 0.09, -0.38],
                    [0.06, 0.1, 0.06],
                    [0., 0.],
                    [2., 2., 2.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    [1., 0.15, 0.15],
                );
                for x in [-0.25, 0.25] {
                    self.rig_box(
                        a,
                        [x, 0.48, 0.],
                        [0.1, 0.3, 0.3],
                        [16., 16.],
                        [4., 6., 4.],
                        slot,
                        a.walk.sin() * 0.25,
                        0.55,
                        yaw,
                        tint,
                    );
                }
            }
        }
    }
}

impl Renderer {
    fn firstperson_arm(&mut self, swing: f32, held: u16, walk: f32, time: f32, enchanted: bool) {
        let arc = (swing / crate::hand_animation::DURATION * std::f32::consts::PI).sin();
        let bob_x = walk.sin() * 0.028;
        let bob_y = -(walk.cos().abs()) * 0.024;
        // BedrockfirstpersoncontrollerhidesrightArm/rightSleeve forordinaryitems.

        if held != 0 {
            let (shift, angles) = crate::hand_animation::first_person(swing, true);
            let center = [0.62 + bob_x, 1.24 + bob_y, -1.35];
            let yaw = -0.45f32;
            let size = 0.34 * 1.8;
            let pivot = if item_sprite(held).is_some()
                && !matches!(held, 126..=137 | 155..=170 | 177..=186 | 201..=206 | 214..=217 | 224 | 231 | 232 | 237 | 238 | 247 | 250..=253 | 262 | 263 | 269)
            {
                [
                    center[0] + 0.22 * size * yaw.cos(),
                    center[1] - 0.35 * size,
                    center[2] - 0.22 * size * yaw.sin(),
                ]
            } else {
                [center[0], center[1] - 0.08, center[2]]
            };
            let mut delta = crate::hand_animation::matrix(angles);
            let mut movement = shift;
            if let Some(pack) = &self.assets {
                let id = if self.player_skin.slim { 1 } else { 0 };
                let (_, idle) = pack.pose_with_hand_frame(id, 0., 0., Some((4, 0.)));
                let (_, active) = pack.pose_with_hand_frame(id, 0., 0., Some((4, swing)));
                if let (Some((rest, r)), Some((pose, a))) = (idle, active) {
                    (movement, delta) =
                        crate::hand_animation::camera_bone_delta((rest, r), (pose, a));
                }
            }
            let start = self.ui.len();
            self.held_geometry(held, center, yaw, 0.34);
            let glint = if enchanted {
                0.5 + 0.5 * (time * 4.5).sin()
            } else {
                0.0
            };
            for v in &mut self.ui[start..] {
                let q = std::array::from_fn::<_, 3, _>(|i| v.p[i] - pivot[i]);
                v.p = std::array::from_fn(|row| {
                    pivot[row]
                        + movement[row]
                        + (0..3).map(|k| delta[row * 4 + k] * q[k]).sum::<f32>()
                });
                if enchanted {
                    let wave = 0.5 + 0.5 * ((v.p[0] * 6. + v.p[1] * 6. + time * 4.5).sin());
                    let boost = 0.20 + 0.28 * glint * wave;
                    v.c[0] = (v.c[0] + boost * 0.95).min(1.45);
                    v.c[1] = (v.c[1] + boost * 0.25).min(1.25);
                    v.c[2] = (v.c[2] + boost * 1.25).min(1.55);
                }
            }
            return;
        }

        if let Some(pack) = &self.assets {
            let id = if self.player_skin.slim { 1 } else { 0 };
            let (points, rest) = pack.pose_with_hand_frame(id, 0., 0., Some((4, 0.)));
            let (_, active) = pack.pose_with_hand_frame(id, 0., 0., Some((4, swing)));
            if let (Some(rest), Some(active)) = (rest, active) {
                let (m, d) = crate::hand_animation::camera_bone_delta(rest, active);
                let anchor = rest.0.map(|v| v * 0.9375);
                for (p, uv, shade) in points {
                    let q = std::array::from_fn::<_, 3, _>(|i| p[i] * 0.9375 - anchor[i]);
                    let v = std::array::from_fn::<_, 3, _>(|r| {
                        anchor[r] + m[r] + (0..3).map(|k| d[r * 4 + k] * q[k]).sum::<f32>()
                    });
                    self.imported.push(Vertex {
                        p: [v[0] + 0.2, v[1] + 0.10, v[2] - 2.40],
                        c: [shade; 3],
                        uv,
                    });
                }
            }
            return;
        }
        let mut a = crate::actors::Actor {
            young: 0,
            rest: 0,
            kind: 2,
            health: 20,
            pos: [0.; 3],
            vy: 0.,
            phase: 0.,
            cooldown: 0.,
            respawn: 0.,
            yaw: 0.,
            walk: 0.,
        };
        let arc = (swing / crate::hand_animation::DURATION * std::f32::consts::PI).sin();
        a.pos = [0.62 - arc * 0.18, 0.28 + arc * 0.03, -1.45 - arc * 0.12];
        let angle =
            -0.55 - (swing / crate::hand_animation::DURATION * std::f32::consts::PI).sin() * 0.8;
        let width = if self.player_skin.slim {
            3. / 16.
        } else {
            4. / 16.
        };
        let start = self.ui.len();
        self.rig_box(
            &a,
            [0., 0.75, 0.],
            [width, 0.75, 0.25],
            [40., 16.],
            [if self.player_skin.slim { 3. } else { 4. }, 12., 4.],
            1,
            angle,
            1.08,
            -0.80,
            [1.; 3],
        );
        self.flip_hand_uv(start, 20., if self.player_skin.slim { 3. } else { 4. });
        let start = self.ui.len();
        self.rig_box(
            &a,
            [0., 0.75, 0.],
            [width + 0.008, 0.758, 0.258],
            [40., 32.],
            [if self.player_skin.slim { 3. } else { 4. }, 12., 4.],
            1,
            angle,
            1.08,
            -0.80,
            [1.; 3],
        );
        self.flip_hand_uv(start, 36., if self.player_skin.slim { 3. } else { 4. });
        self.held_geometry(
            held,
            [0.62 - arc * 0.18, 1.24 + arc * 0.03, -1.35 - arc * 0.12],
            -0.45,
            0.34,
        );
    }
    fn avatar_preview(&mut self, emote: (u8, f32)) {
        if self.assets.is_some() {
            self.asset_model(
                if self.player_skin.slim { 1 } else { 0 },
                [0.35, if emote.0 == 3 { 0.38 } else { -0.12 }, -3.2],
                std::f32::consts::PI,
                0.,
                0.,
                Some(emote),
                0.,
            );
            return;
        }
        self.local_avatar(emote, [0.35, 0., -3.], std::f32::consts::PI, 0., 0, 0.);
    }
    fn local_avatar(
        &mut self,
        emote: (u8, f32),
        pos: [f32; 3],
        yaw: f32,
        walk: f32,
        held: u16,
        swing: f32,
    ) {
        let a = crate::actors::Actor {
            young: 0,
            rest: 0,
            kind: 2,
            health: 20,
            pos,
            vy: 0.,
            phase: 0.,
            cooldown: 0.,
            respawn: 0.,
            yaw,
            walk,
        };
        let gait = walk.sin() * 0.48;
        let slim = self.player_skin.slim;
        let arm = if slim { 3. } else { 4. };
        let sit = emote.0 == 3;
        let wave = (emote.1 * 9.).sin() * 0.35;
        self.rig_box(
            &a,
            [0., 1.55, 0.],
            [0.45; 3],
            [0., 0.],
            [8.; 3],
            1,
            0.,
            0.,
            yaw,
            [1.; 3],
        );
        self.rig_box(
            &a,
            [0., 1., 0.],
            [0.45, 0.675, 0.225],
            [16., 16.],
            [8., 12., 4.],
            1,
            0.,
            0.,
            yaw,
            [1.; 3],
        );
        self.rig_box(
            &a,
            [0., 1.55, 0.],
            [0.467; 3],
            [32., 0.],
            [8.; 3],
            1,
            0.,
            0.,
            yaw,
            [1.; 3],
        );
        self.rig_box(
            &a,
            [0., 1., 0.],
            [0.467, 0.683, 0.242],
            [16., 32.],
            [8., 12., 4.],
            1,
            0.,
            0.,
            yaw,
            [1.; 3],
        );
        for i in 0..2 {
            let sign = if i == 0 { -1. } else { 1. };
            self.rig_box(
                &a,
                [sign * 0.1125, 0.3375, 0.],
                [0.225, 0.675, 0.225],
                if i == 0 { [0., 16.] } else { [16., 48.] },
                [4., 12., 4.],
                1,
                if sit { 1.4 } else { sign * gait },
                0.675,
                yaw,
                [1.; 3],
            );
            let angle = match emote.0 {
                0 => {
                    if i == 0 {
                        2.2 + wave
                    } else {
                        0.
                    }
                }
                1 => 2.8 + wave,
                2 => {
                    if i == 0 {
                        1.55
                    } else {
                        0.
                    }
                }
                _ if i == 0 && held != 0 => {
                    0.38 + 0.85
                        * (swing * std::f32::consts::PI / crate::hand_animation::DURATION).sin()
                }
                _ => -sign * gait,
            };
            if i == 0 && held != 0 {
                let x = sign * (0.225 + arm * 0.028);
                let z = -0.64 * angle.sin();
                self.held_geometry(
                    held,
                    [
                        pos[0] + x * yaw.cos() + z * yaw.sin(),
                        pos[1] + 1.3375 - 0.64 * angle.cos(),
                        pos[2] - x * yaw.sin() + z * yaw.cos(),
                    ],
                    yaw,
                    if item_sprite(held).is_some() {
                        0.51
                    } else {
                        0.27
                    },
                );
            }
            self.rig_box(
                &a,
                [sign * (0.225 + arm * 0.028), 1., 0.],
                [arm * 0.05625, 0.675, 0.225],
                if i == 0 { [40., 16.] } else { [32., 48.] },
                [arm, 12., 4.],
                1,
                angle,
                1.3375,
                yaw,
                [1.; 3],
            );
            self.rig_box(
                &a,
                [sign * 0.1125, 0.3375, 0.],
                [0.233, 0.683, 0.233],
                if i == 0 { [0., 32.] } else { [0., 48.] },
                [4., 12., 4.],
                1,
                if sit { 1.4 } else { sign * gait },
                0.675,
                yaw,
                [1.; 3],
            );
            self.rig_box(
                &a,
                [sign * (0.225 + arm * 0.028), 1., 0.],
                [arm * 0.05625 + 0.008, 0.683, 0.233],
                if i == 0 { [40., 32.] } else { [48., 48.] },
                [arm, 12., 4.],
                1,
                angle,
                1.3375,
                yaw,
                [1.; 3],
            );
        }
    }
}

fn block_uv(id: usize, t: [f32; 2]) -> [f32; 2] {
    if id >= 128 {
        return crate::expansion::uv(id, t);
    }
    if id == 29 {
        return [(160.5 + t[0] * 15.) / 256., (16.5 + t[1] * 15.) / 128.];
    }
    if id == 44 {
        return [(240.5 + t[0] * 15.) / 256., (16.5 + t[1] * 15.) / 128.];
    }

    let (tile, ox, oy) = if id >= 16 {
        (id - 16, 192., 64.)
    } else {
        (id, 0., 0.)
    };
    [
        (ox + (tile % 4) as f32 * 16. + 0.5 + t[0] * 15.) / 256.,
        (oy + (tile / 4) as f32 * 16. + 0.5 + t[1] * 15.) / 128.,
    ]
}
fn stream_color(x: usize, y: usize, frame: usize, flow: bool) -> [u8; 4] {
    let u = (x + if flow { 0 } else { frame / 2 }) & 15;
    let v = (y + 32 - if flow { frame } else { frame / 2 }) & 15;
    let wave = if flow {
        (u + ((v / 4 + u / 4) & 1)) % 8
    } else {
        (v + ((u / 2 + v / 4) & 3)) % 8
    };
    let glint = if wave == 0 && ((u + v) / 3) % 3 != 0 {
        44
    } else {
        0
    };
    let n = (((u * 7) ^ (v * 13)) & 15) as u8;
    [30 + n + glint, 112 + n + glint, 193 + n + glint, 255]
}
pub fn check_stream() {
    let atlas = object_atlas();
    for (tile, flow) in [(7, false), (15, true)] {
        for f in 0..32 {
            for y in 0..16 {
                for x in 0..16 {
                    let c = stream_color(x, y, f, flow);
                    assert!(c[2] > c[1] && c[1] > c[0] && c[2] >= 193 && c[3] == 255);
                    let offset = ((tile / 4 * 16 + y) * 64 + tile % 4 * 16 + x) * 4;
                    if f == 0 {
                        assert_eq!(c, &atlas[offset..offset + 4]);
                    }
                }
            }
        }
    }
    println!("V027_WATER_BOTH_TILES_32_FRAMES_PASS");
}
fn object_atlas() -> Vec<u8> {
    let mut b = vec![255u8; 64 * 64 * 4];
    for y in 0..64usize {
        for x in 0..64usize {
            let id = 16 + y / 16 * 4 + x / 16;
            let px = x % 16;
            let py = y % 16;
            let mut c = COLORS[id.min(31)];
            let edge = px == 0 || px == 15 || py == 0 || py == 15;
            let mut alpha = 255;
            let shade = match id {
                16 => {
                    if edge || py == 6 {
                        0.45
                    } else if (7..9).contains(&px) && (6..11).contains(&py) {
                        1.5
                    } else {
                        1.
                    }
                }
                17 => {
                    if (3..13).contains(&px) && (7..13).contains(&py) {
                        0.15
                    } else if edge {
                        0.6
                    } else {
                        1.
                    }
                }
                18 | 26 => {
                    if py > 12 {
                        c = [0.46, 0.28, 0.14];
                    } else if id == 26 && py < 8 {
                        c = [0.9, 0.87, 0.75];
                    }
                    1.
                }
                19 | 25 | 27 | 28 => {
                    if px == 0 || px == 7 || px == 15 || py % 8 == 0 {
                        0.5
                    } else {
                        1.
                    }
                }
                20 => {
                    c = if py < 5 {
                        [1., 0.68, 0.12]
                    } else {
                        [0.5, 0.3, 0.13]
                    };
                    1.
                }
                21 | 22 | 24 => {
                    let stem = (7..9).contains(&px);
                    let leaf = py > 5 && ((px as i32 - 8).abs() + (py as i32 - 8).abs() < 7);
                    if !stem && !leaf {
                        alpha = 0;
                    }
                    if id == 22 && py < 8 {
                        c = [0.94, 0.3, 0.48];
                    } else if id == 24 && py > 12 {
                        c = [0.42, 0.28, 0.14];
                    }
                    1.
                }
                23 | 31 => {
                    let i = (y * 64 + x) * 4;
                    b[i..i + 4].copy_from_slice(&stream_color(px, py, 0, id == 31));
                    continue;
                }
                _ => 1.,
            };
            let i = (y * 64 + x) * 4;
            for k in 0..3 {
                b[i + k] = (c[k] * shade * 255.).clamp(0., 255.) as u8;
            }
            b[i + 3] = alpha;
        }
    }
    b
}

impl Renderer {
    fn flip_hand_uv(&mut self, start: usize, v: f32, width: f32) {
        for (i, vertex) in self.ui[start..].iter_mut().enumerate() {
            match i / 6 {
                2 => vertex.uv[0] += width / 256.,
                3 => vertex.uv[0] -= width / 256.,
                _ => vertex.uv[1] = (2. * v + 12.) / 128. - vertex.uv[1],
            }
        }
    }
}

impl Renderer {
    pub unsafe fn load_pack(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        if !path.exists() {
            println!("BEDROCK_PACK_ABSENT using_original_BrickRust_art=true");
            return Ok(());
        }
        self.expansion_pixels =
            crate::expansion::load_texture(&path.with_file_name("expansion.brtex"))?;
        if self.expansion_pixels.is_some() {
            println!("V018_EXPANSION_TEXTURE_LOADED blocks13 items24 professions3");
        }

        let pack = crate::assets::Pack::load(path)?;
        (self.gl.GenTextures)(1, &mut self.asset_texture);
        (self.gl.BindTexture)(0x0de1, self.asset_texture);
        for n in [0x2800, 0x2801] {
            (self.gl.TexParameteri)(0x0de1, n, 0x2600);
        }
        for n in [0x2802, 0x2803] {
            (self.gl.TexParameteri)(0x0de1, n, 0x812f);
        }
        self.assets = Some(pack);
        let skin = self.player_skin.clone();
        self.set_skin(&skin);
        Ok(())
    }
    fn asset_model(
        &mut self,
        id: u32,
        pos: [f32; 3],
        yaw: f32,
        walk: f32,
        look: f32,
        emote: Option<(u8, f32)>,
        hit: f32,
    ) -> Option<([f32; 3], [f32; 12])> {
        let (sine, cosine) = yaw.sin_cos();
        if let Some(pack) = &self.assets {
            let (points, hand) = pack.pose_with_hand_frame(id, walk, look, emote);
            for (p, mut uv, shade) in points {
                if id == 2
                    && (1..=3).contains(&self.villager_variant)
                    && self.expansion_pixels.is_some()
                {
                    let t = 8 + self.villager_variant as usize;
                    uv[0] += (t % 4 * 128) as f32 / 512. - 0.5;
                    uv[1] += (t / 4 * 128) as f32 / 512.;
                }

                let p = if id <= 1 { p.map(|v| v * 0.9375) } else { p }; // installed player.entity scripts.scale

                self.imported.push(Vertex {
                    p: [
                        pos[0] + p[0] * cosine + p[2] * sine,
                        pos[1] + p[1],
                        pos[2] - p[0] * sine + p[2] * cosine,
                    ],
                    c: if hit > 0. {
                        [shade, shade * 0.35, shade * 0.35]
                    } else {
                        [shade; 3]
                    },
                    uv,
                });
            }
            return hand.map(|(p, basis)| {
                let p = if id <= 1 { p.map(|v| v * 0.9375) } else { p };
                (
                    [
                        pos[0] + p[0] * cosine + p[2] * sine,
                        pos[1] + p[1],
                        pos[2] - p[0] * sine + p[2] * cosine,
                    ],
                    basis,
                )
            });
        }
        None
    }
    unsafe fn flush_imported(&mut self) {
        if self.imported.is_empty() {
            return;
        }
        (self.gl.BindTexture)(0x0de1, self.asset_texture);
        (self.gl.Uniform1f)(self.uv_scale, 1.);
        (self.gl.BindBuffer)(0x8892, self.scratch);
        (self.gl.BufferData)(
            0x8892,
            (self.imported.len() * 32) as isize,
            self.imported.as_ptr() as _,
            0x88e0,
        );
        self.attribs();
        (self.gl.DrawArrays)(4, 0, self.imported.len() as i32);
        self.imported.clear();
        (self.gl.BindTexture)(0x0de1, self.texture);
        (self.gl.Uniform1f)(self.uv_scale, 0.25);
    }
    unsafe fn animate_water(&mut self, time: f32) {
        let f = ((time * 10.) as usize) % 32;
        if f == self.water_frame {
            return;
        }
        // Keep source and current animated even when no external art is installed.
        for (i, tile) in [23usize, 31].into_iter().enumerate() {
            let local = tile - 16;
            let mut generated = [0u8; 1024];
            let pixels = if let Some(p) = &self.assets {
                let offset = (i * 32 + f) * 1024;
                &p.water[offset..offset + 1024]
            } else {
                for (index, pixel) in generated.chunks_exact_mut(4).enumerate() {
                    pixel.copy_from_slice(&stream_color(index % 16, index / 16, f, i == 1));
                }
                &generated[..]
            };
            (self.gl.TexSubImage2D)(
                0x0de1,
                0,
                (192 + local % 4 * 16) as i32,
                (64 + local / 4 * 16) as i32,
                16,
                16,
                0x1908,
                0x1401,
                pixels.as_ptr() as _,
            );
        }
        // Live animated 7-color Rainbow Wool (block tile 427 + item icon 247)
        let rw = crate::art_pack::rainbow_wool_frame(time);
        for ty in [416i32, 432i32] {
            (self.gl.TexSubImage2D)(
                0x0de1,
                0,
                176,
                ty,
                16,
                16,
                0x1908,
                0x1401,
                rw.as_ptr() as _,
            );
        }
        // Live animated Molten Lava (block 121, tile 390 at x=96, y=384)
        let lv = crate::art_pack::lava_frame(f);
        (self.gl.TexSubImage2D)(
            0x0de1,
            0,
            96,
            384,
            16,
            16,
            0x1908,
            0x1401,
            lv.as_ptr() as _,
        );
        // Live animated Portals (Nether 384/385, End 386, Sift 387 at y=384, x=0..64)
        for kind in 0..4usize {
            let pt = crate::art_pack::portal_frame(kind, f);
            (self.gl.TexSubImage2D)(
                0x0de1,
                0,
                (kind * 16) as i32,
                384,
                16,
                16,
                0x1908,
                0x1401,
                pt.as_ptr() as _,
            );
        }
        // Live animated Fire (block 146, tile 496 at x=0, y=496)
        let fl = crate::transport_env::fire_frame(f);
        (self.gl.TexSubImage2D)(
            0x0de1,
            0,
            0,
            496,
            16,
            16,
            0x1908,
            0x1401,
            fl.as_ptr() as _,
        );
        self.water_frame = f;
    }
    /// Lightweight Bedrock-style 3D world animations:
    /// Enchanting Table floating/opening rotating book + bookshelf rune streams,
    /// Torch/Redstone/Furnace/Lava embers, and Brewing Stand potion bubbles.
    fn draw_world_animations(&mut self, w: &World, planes: &FrustumPlanes) {
        let t = w.game_time;
        let px = w.player[0].floor() as i32;
        let py = w.player[1].floor() as i32;
        let pz = w.player[2].floor() as i32;
        let x0 = (px - 14).max(0);
        let x1 = (px + 14).min(X - 1);
        let y0 = (py - 4).max(1);
        let y1 = (py + 6).min(Y - 1);
        let z0 = (pz - 14).max(0);
        let z1 = (pz + 14).min(Z - 1);
        let mut enchant_count = 0usize;
        let mut fx_count = 0usize;
        let mut torch_sc: Option<(f32, f32)> = None;
        let mut flutter_sin: Option<f32> = None;
        let mut brew_sc: Option<[(f32, f32); 3]> = None;
        for y in y0..=y1 {
            let yf = y as f32;
            let y_base = (y * Z) as usize;
            let above_y_base = ((y + 1) * Z) as usize;
            let has_above = y + 1 < Y;
            for z in z0..=z1 {
                let zf = z as f32;
                let row_base = (y_base + z as usize) * X as usize;
                let above_row_base = (above_y_base + z as usize) * X as usize;
                let row = &w.blocks[row_base + x0 as usize..=row_base + x1 as usize];
                for (dx_i, &id) in row.iter().enumerate() {
                    if id < 20 || (id > 20 && id < 121) {
                        continue;
                    }
                    let x = x0 + dx_i as i32;
                    match id {
                        // Enchanting Table (123): Floating rotating open 3D book + bookshelf rune stream!
                        123 if enchant_count < 6 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf - 1.5, yf, zf - 1.5],
                                [xf + 2.5, yf + 2.3, zf + 2.5],
                            ) {
                                continue;
                            }
                            enchant_count += 1;
                            let cx = xf + 0.5;
                            let cz = zf + 0.5;
                            let dx = w.player[0] - cx;
                            let dz = w.player[2] - cz;
                            let dist = dx.hypot(dz);
                            let yaw = if dist < 8.0 {
                                dx.atan2(dz)
                            } else {
                                t * 0.75 + (x + z) as f32
                            };
                            let bob = (t * 2.6 + (x * 3 + z * 5) as f32).sin() * 0.065;
                            let by = yf + 0.96 + bob;
                            let open = ((6.5 - dist) / 2.8).clamp(0.22, 1.0);
                            let (sn, cs) = yaw.sin_cos();
                            if planes.box_visible(
                                [xf, yf + 0.8, zf],
                                [xf + 1.0, yf + 1.25, zf + 1.0],
                            ) {
                                let spread = 0.08 + 0.10 * open;
                                let lift = 0.035 * open;
                                let fs = *flutter_sin.get_or_insert_with(|| (t * 6.0).sin() * 0.025);
                                let flutter = fs * open;
                                // Gold book spine
                                self.actor_cube_sc([cx, by - 0.015, cz], [0.055, 0.045, 0.34], [0.92, 0.74, 0.22], cs, sn);
                                // Left & right crimson-purple leather covers + cream open pages
                                for side in [-1.0f32, 1.0f32] {
                                    let lx = side * spread;
                                    let p_cover = [cx + lx * cs, by + lift * 0.4, cz - lx * sn];
                                    self.actor_cube_sc(p_cover, [0.20, 0.03, 0.34], [0.58, 0.14, 0.26], cs, sn);
                                    let p_page = [cx + lx * 0.92 * cs, by + 0.032 + lift + if side > 0. { flutter } else { -flutter * 0.4 }, cz - lx * 0.92 * sn];
                                    self.actor_cube_sc(p_page, [0.17, 0.025, 0.30], [0.96, 0.93, 0.80], cs, sn);
                                }
                            }
                            // Floating glowing rune particles drifting from nearby Bookshelves (50) into the book
                            let mut runes = 0usize;
                            for dy in 0..=1i32 {
                                let sy = y + dy;
                                if sy < 1 || sy >= Y {
                                    continue;
                                }
                                let syf = sy as f32 + 0.55;
                                for rdx in -2i32..=2 {
                                    for rdz in -2i32..=2 {
                                        if rdx.abs().max(rdz.abs()) != 2 || runes >= 15 {
                                            continue;
                                        }
                                        let bx = x + rdx;
                                        let bz = z + rdz;
                                        if !World::inside(bx, sy, bz) || w.get(bx, sy, bz) != 50 {
                                            continue;
                                        }
                                        if w.get(x + rdx.signum(), sy, z + rdz.signum()) != 0 {
                                            continue;
                                        }
                                        let phase = (t * 0.55 + runes as f32 * 0.27).fract();
                                        let sx = bx as f32 + 0.5 - rdx.signum() as f32 * 0.35;
                                        let sz = bz as f32 + 0.5 - rdz.signum() as f32 * 0.35;
                                        let rx = sx + (cx - sx) * phase;
                                        let rz = sz + (cz - sz) * phase;
                                        let arc = (phase * std::f32::consts::PI).sin() * 0.38;
                                        let ry = syf + (by + 0.10 - syf) * phase + arc;
                                        if planes.box_visible(
                                            [rx - 0.06, ry - 0.06, rz - 0.06],
                                            [rx + 0.06, ry + 0.06, rz + 0.06],
                                        ) {
                                            let col = if runes % 2 == 0 {
                                                [0.86, 0.52, 1.0]
                                            } else {
                                                [0.45, 0.94, 1.0]
                                            };
                                            self.actor_cube([rx, ry, rz], [0.055, 0.055, 0.055], col, t * 2.5 + runes as f32);
                                        }
                                        runes += 1;
                                    }
                                }
                            }
                        }
                        // Torch (20) & Redstone Torch (126): flickering flame & rising spark/smoke
                        20 | 126 if fx_count < 48 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf + 0.35, yf + 0.70, zf + 0.35],
                                [xf + 0.65, yf + 1.30, zf + 0.65],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let (torch_s, torch_c) = *torch_sc.get_or_insert_with(|| (t * 2.).sin_cos());
                            let seed = (x * 31 + y * 17 + z * 43) as f32;
                            let ph = (t * 1.4 + seed * 0.19).fract();
                            let flicker = 0.055 + 0.02 * (t * 14. + seed).sin();
                            let col = if id == 20 { [1.0, 0.86, 0.28] } else { [1.0, 0.20, 0.14] };
                            self.actor_cube_sc(
                                [xf + 0.5, yf + 0.84, zf + 0.5],
                                [flicker, flicker * 1.2, flicker],
                                col,
                                torch_c,
                                torch_s,
                            );
                            let drift = (t * 3. + seed).sin() * 0.06;
                            self.actor_cube_sc(
                                [xf + 0.5 + drift, yf + 0.86 + ph * 0.36, zf + 0.5 - drift],
                                [0.045, 0.045, 0.045],
                                if id == 20 { [0.42, 0.42, 0.45] } else { [1.0, 0.32, 0.22] },
                                1.,
                                0.,
                            );
                        }
                        // Active Redstone Dust (125) & Repeater ON (136): subtle rising redstone spark
                        125 | 136 if fx_count < 48 && ((x + z) & 1) == 0 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf + 0.25, yf, zf + 0.25],
                                [xf + 0.75, yf + 0.45, zf + 0.75],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let seed = (x * 19 + z * 37) as f32;
                            let ph = (t * 0.9 + seed * 0.13).fract();
                            let (ss, sc) = seed.sin_cos();
                            self.actor_cube_sc(
                                [xf + 0.5 + ss * 0.2, yf + 0.08 + ph * 0.30, zf + 0.5 + sc * 0.2],
                                [0.04, 0.04, 0.04],
                                [1.0, 0.22, 0.16],
                                1.,
                                0.,
                            );
                        }
                        // Brewing Stand (133): rising colorful potion vapor bubbles
                        133 if fx_count < 48 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf + 0.25, yf + 0.55, zf + 0.25],
                                [xf + 0.75, yf + 1.25, zf + 0.75],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let bsc = *brew_sc.get_or_insert_with(|| {
                                std::array::from_fn(|k| (t * 1.8 + k as f32 * 2.09).sin_cos())
                            });
                            let cols = [[0.42, 0.88, 1.0], [1.0, 0.48, 0.78], [1.0, 0.66, 0.25]];
                            let base_ph = t * 0.85 + (x + z) as f32 * 0.1;
                            for k in 0..3 {
                                let ph = (base_ph + k as f32 * 0.33).fract();
                                let (sn, cs) = bsc[k];
                                self.actor_cube_sc(
                                    [xf + 0.5 + cs * 0.18, yf + 0.62 + ph * 0.55, zf + 0.5 + sn * 0.18],
                                    [0.055, 0.055, 0.055],
                                    cols[k],
                                    cs,
                                    sn,
                                );
                            }
                        }
                        // Campfire (154): animated 3D flame, rising smoke column, and cooking items
                        154 if fx_count < 48 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf, yf + 0.2, zf],
                                [xf + 1.0, yf + 2.6, zf + 1.0],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let seed = (x * 17 + z * 31) as f32;
                            let flick = 0.22 + 0.08 * (t * 14. + seed).sin();
                            self.actor_cube_sc(
                                [xf + 0.5, yf + 0.56, zf + 0.5],
                                [0.34, flick + 0.16, 0.34],
                                [1.0, 0.54, 0.12],
                                1.,
                                0.,
                            );
                            self.actor_cube_sc(
                                [xf + 0.5, yf + 0.52, zf + 0.5],
                                [0.20, flick, 0.20],
                                [1.0, 0.90, 0.34],
                                1.,
                                0.,
                            );
                            for k in 0..3 {
                                let ph = (t * 0.65 + k as f32 * 0.33 + seed * 0.1).fract();
                                self.actor_cube_sc(
                                    [xf + 0.5 + (ph * 5. + seed).sin() * 0.12, yf + 0.8 + ph * 1.6, zf + 0.5],
                                    [0.14, 0.14, 0.14],
                                    [0.52, 0.52, 0.56],
                                    1.,
                                    0.,
                                );
                            }
                            if let Some(slots) = w.nether.campfires.get(&[x, y, z]) {
                                let corners = [(0.24, 0.24), (0.76, 0.24), (0.24, 0.76), (0.76, 0.76)];
                                for (idx, &(fid, _)) in slots.iter().enumerate() {
                                    if fid != 0 {
                                        let (ox, oz) = corners[idx];
                                        self.actor_cube_sc(
                                            [xf + ox, yf + 0.48, zf + oz],
                                            [0.20, 0.07, 0.20],
                                            [0.82, 0.42, 0.24],
                                            1.,
                                            0.,
                                        );
                                    }
                                }
                            }
                        }
                        // Fire (146): rising glowing flame embers & smoke wisps
                        146 if fx_count < 48 => {
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf + 0.1, yf + 0.2, zf + 0.1],
                                [xf + 0.9, yf + 1.5, zf + 0.9],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let seed = (x * 29 + z * 17) as f32;
                            let ph = (t * 1.6 + seed * 0.23).fract();
                            let (ss, sc) = (seed + t * 2.).sin_cos();
                            self.actor_cube_sc(
                                [xf + 0.5 + ss * 0.22, yf + 0.35 + ph * 0.95, zf + 0.5 + sc * 0.22],
                                [0.06, 0.06, 0.06],
                                [1.0, 0.58 + 0.35 * (1. - ph), 0.12],
                                sc,
                                ss,
                            );
                        }
                        // Lava (121): sparse popping molten ember sparks
                        121 if fx_count < 48 && ((x * 13 + z * 29) & 7) == 0 => {
                            if has_above && w.blocks[above_row_base + x as usize] != 0 {
                                continue;
                            }
                            let xf = x as f32;
                            if !planes.box_visible(
                                [xf + 0.18, yf + 0.80, zf + 0.18],
                                [xf + 0.82, yf + 1.42, zf + 0.82],
                            ) {
                                continue;
                            }
                            fx_count += 1;
                            let seed = (x * 23 + z * 41) as f32;
                            let ph = (t * 0.75 + seed * 0.17).fract();
                            let arc = (ph * std::f32::consts::PI).sin() * 0.45;
                            let (ss, sc) = seed.sin_cos();
                            self.actor_cube(
                                [xf + 0.5 + ss * 0.25, yf + 0.88 + arc, zf + 0.5 + sc * 0.25],
                                [0.055, 0.055, 0.055],
                                [1.0, 0.68, 0.14],
                                ph * 3.,
                            );
                        }
                        _ => {}
                    }
                    if enchant_count >= 6 && fx_count >= 48 {
                        break;
                    }
                }
                if enchant_count >= 6 && fx_count >= 48 {
                    break;
                }
            }
            if enchant_count >= 6 && fx_count >= 48 {
                break;
            }
        }
        // Render 3D Minecarts & Oak Boats
        for v in &w.transport.vehicles {
            if !planes.box_visible(
                [v.pos[0] - 1.1, v.pos[1] - 0.3, v.pos[2] - 1.1],
                [v.pos[0] + 1.1, v.pos[1] + 1.1, v.pos[2] + 1.1],
            ) {
                continue;
            }
            let (sn, cs) = v.yaw.sin_cos();
            let mut part = |lx: f32, ly: f32, lz: f32, sz: [f32; 3], col: [f32; 3]| {
                self.actor_cube_sc(
                    [v.pos[0] + lx * cs + lz * sn, v.pos[1] + ly, v.pos[2] - lx * sn + lz * cs],
                    sz,
                    col,
                    cs,
                    sn,
                );
            };
            if v.kind == crate::transport_env::VEHICLE_MINECART {
                let iron = [0.64, 0.67, 0.72];
                let dark = [0.24, 0.26, 0.30];
                part(0., 0.12, 0., [0.76, 0.10, 0.92], dark);
                part(-0.36, 0.36, 0., [0.08, 0.44, 0.92], iron);
                part(0.36, 0.36, 0., [0.08, 0.44, 0.92], iron);
                part(0., 0.36, -0.44, [0.76, 0.44, 0.08], iron);
                part(0., 0.36, 0.44, [0.76, 0.44, 0.08], iron);
                for wx in [-0.30, 0.30] {
                    for wz in [-0.32, 0.32] {
                        part(wx, 0.05, wz, [0.10, 0.14, 0.14], [0.16, 0.18, 0.20]);
                    }
                }
            } else {
                let oak = [0.68, 0.48, 0.25];
                let trim = [0.48, 0.31, 0.15];
                let bob = (t * 2.5 + v.pos[0]).sin() * 0.03;
                part(0., 0.10 + bob, 0., [1.05, 0.12, 1.38], trim);
                part(-0.48, 0.28 + bob, 0., [0.10, 0.32, 1.38], oak);
                part(0.48, 0.28 + bob, 0., [0.10, 0.32, 1.38], oak);
                part(0., 0.28 + bob, -0.66, [1.05, 0.32, 0.10], oak);
                part(0., 0.28 + bob, 0.66, [1.05, 0.32, 0.10], oak);
                // Oars
                for side in [-1.0f32, 1.0f32] {
                    part(side * 0.68, 0.34 + bob, 0.05, [0.44, 0.07, 0.09], [0.78, 0.58, 0.34]);
                }
            }
        }
        // Render 3D Fishing Bobber & segmented fishing line
        if let Some(bob) = &w.transport.bobber {
            let dip = if bob.bite > 0. {
                -0.16 + (t * 22.).sin() * 0.06
            } else {
                (t * 3.2).sin() * 0.03
            };
            let bp = [bob.pos[0], bob.pos[1] + dip, bob.pos[2]];
            self.actor_cube_sc([bp[0], bp[1] + 0.05, bp[2]], [0.14, 0.10, 0.14], [0.92, 0.18, 0.14], 1., 0.);
            self.actor_cube_sc([bp[0], bp[1] - 0.04, bp[2]], [0.14, 0.09, 0.14], [0.96, 0.96, 0.98], 1., 0.);
            let tip = [
                w.player[0] + w.player[3].cos() * 0.35 + w.player[3].sin() * 0.45,
                w.player[1] + 1.35,
                w.player[2] + w.player[3].sin() * 0.35 - w.player[3].cos() * 0.45,
            ];
            for k in 1..=8 {
                let s = k as f32 / 9.;
                let sag = (s * std::f32::consts::PI).sin() * 0.18;
                let lp = [
                    tip[0] + (bp[0] - tip[0]) * s,
                    tip[1] + (bp[1] + 0.08 - tip[1]) * s - sag,
                    tip[2] + (bp[2] - tip[2]) * s,
                ];
                self.actor_cube_sc(lp, [0.025, 0.025, 0.025], [0.92, 0.94, 0.98], 1., 0.);
            }
        }
        // Render 3D Crossbow Bolts & Loyalty Tridents
        for pr in &w.nether.projectiles {
            let yaw = pr.vel[0].atan2(pr.vel[2]);
            if pr.kind == crate::nether_combat::PROJ_TRIDENT {
                self.actor_cube(pr.pos, [0.07, 0.07, 1.05], [0.30, 0.78, 0.72], yaw);
                let (sn, cs) = yaw.sin_cos();
                for side in [-0.14f32, 0.0, 0.14] {
                    self.actor_cube_sc(
                        [pr.pos[0] + side * cs + 0.56 * sn, pr.pos[1], pr.pos[2] - side * sn + 0.56 * cs],
                        [0.05, 0.05, 0.28],
                        [0.54, 0.95, 0.90],
                        cs,
                        sn,
                    );
                }
            } else {
                self.actor_cube(pr.pos, [0.05, 0.05, 0.68], [0.95, 0.85, 0.42], yaw);
            }
        }
    }
}

impl Renderer {
    fn light_sources(&self, w: &World) -> [[f32; 4]; 4] {
        let mut out = [[0.; 4]; 4];
        let mut distances = [f32::MAX; 4];
        let mut add = |p: [f32; 3], radius: f32| {
            let d = (p[0] - w.player[0]).powi(2)
                + (p[1] - w.player[1]).powi(2)
                + (p[2] - w.player[2]).powi(2);
            if d > 24. * 24. {
                return;
            }
            for i in 0..4 {
                if d < distances[i] {
                    for k in (i + 1..4).rev() {
                        distances[k] = distances[k - 1];
                        out[k] = out[k - 1];
                    }
                    distances[i] = d;
                    out[i] = [p[0], p[1], p[2], radius];
                    break;
                }
            }
        };
        if w.bag.enabled && w.bag.active().id == 190 && w.bag.active().count > 0 {
            add([w.player[0], w.player[1] + 1.35, w.player[2]], 16.);
        }
        for p in &w.lights {
            if (p[0] as f32 - w.player[0]).abs() > 25. || (p[2] as f32 - w.player[2]).abs() > 25. {
                continue;
            }
            add(
                [p[0] as f32 + 0.5, p[1] as f32 + 0.65, p[2] as f32 + 0.5],
                if w.get(p[0], p[1], p[2]) == 20 {
                    14.
                } else {
                    15.
                },
            );
        }
        for o in &w.objects {
            if o.kind == 17 && o.input_n > 0 && (o.fuel > 0 || o.flags > 0) {
                add(
                    [
                        o.p[0] as f32 + 0.5,
                        o.p[1] as f32 + 0.5,
                        o.p[2] as f32 + 0.5,
                    ],
                    13.,
                );
            }
        }
        out
    }
    fn held_geometry(&mut self, id: u16, center: [f32; 3], yaw: f32, scale: f32) {
        if id == 0 {
            return;
        }
        if item_sprite(id).is_some()
            && !matches!(id,126..=137|155..=170|177..=186|201..=206|214..=217|224|231|232|237|238|247|250..=253|262|263|269)
        {
            self.held_sprite(id, center, yaw, scale * 1.8);
            return;
        }

        let center = if id == 20 {
            [center[0], center[1] + 0.20, center[2]]
        } else {
            center
        };
        let scale = if id == 20 { scale * 1.7 } else { scale };
        let cube = [if id == 39 {
            ([0.18, 0.05, 0.43], [0.82, 0.95, 0.57])
        } else {
            ([0.; 3], [1.; 3])
        }];
        let shapes = if matches!(id, 20 | 38) {
            crate::content::boxes(if id == 38 { 45 } else { id as u8 })
        } else if id == 231 {
            crate::content::boxes(122)
        } else if id == 232 {
            crate::content::boxes(123)
        } else if id == 252 {
            crate::content::boxes(144)
        } else if id == 253 {
            crate::content::boxes(145)
        } else {
            &cube[..]
        };
        for (lo, hi) in shapes {
            for (face, corners) in FACES.iter().enumerate() {
                let tile = match (id, face) {
                    (1, 2) => 1,
                    (1, 3) => 2,
                    (1, _) => 0,
                    (5, 2) | (5, 3) => 14,
                    (9, 2) => 15,
                    (38, _) => 8,
                    (44, _) => {
                        if self.assets.is_some() {
                            44
                        } else {
                            13
                        }
                    }
                    (47..=60, _) => crate::expansion::block_tile(id as u8, face).unwrap() as u16,
                    _ => id,
                };
                for k in [0, 1, 2, 0, 2, 3] {
                    let q = corners[k];
                    let x = (lo[0] + q[0] * (hi[0] - lo[0]) - 0.5) * scale;
                    let y = (lo[1] + q[1] * (hi[1] - lo[1]) - 0.5) * scale;
                    let z = (lo[2] + q[2] * (hi[2] - lo[2]) - 0.5) * scale;
                    let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                    let shade = [0.82, 0.72, 1., 0.55, 0.88, 0.7][face];
                    self.ui.push(Vertex {
                        p: [
                            center[0] + x * yaw.cos() + z * yaw.sin(),
                            center[1] + y,
                            center[2] - x * yaw.sin() + z * yaw.cos(),
                        ],
                        c: if id == 39 {
                            [shade * 0.08, shade * 0.85, shade * 0.35]
                        } else {
                            [shade; 3]
                        },
                        uv: if id == 39 {
                            [-1., -1.]
                        } else {
                            block_uv(
                                if id == 269 {
                                    if face == 2 { 504 } else { 503 }
                                } else if id == 263 {
                                    502
                                } else if id == 262 {
                                    501
                                } else if id == 253 {
                                    if face == 2 { 474 } else { 475 }
                                } else if id == 252 {
                                    if face == 2 { 473 } else { 472 }
                                } else if id == 251 {
                                    if face == 2 { 469 } else if face == 3 { 470 } else { 467 }
                                } else if id == 250 {
                                    if face == 2 { 468 } else if face == 3 { 470 } else { 467 }
                                } else if id == 247 {
                                    427
                                } else if id == 238 {
                                    if face == 2 || face == 3 { 425 } else { 424 }
                                } else if id == 237 {
                                    422
                                } else if id == 232 {
                                    if face == 2 { 395 } else { 394 }
                                } else if id == 231 {
                                    if face == 2 { 393 } else { 392 }
                                } else if id == 224 {
                                    if face == 2 { 388 } else { 391 }
                                } else if id == 29 && self.assets.is_none() {
                                    451
                                } else if id == 44 && self.assets.is_none() {
                                    459
                                } else if (214..=217).contains(&id) {
                                    368 + id as usize - 214
                                } else if matches!(id,155..=170|177..=186|201..=206) {
                                    288 + id as usize - 155
                                } else if (126..=137).contains(&id) {
                                    256 + id as usize - 126
                                } else {
                                    tile as usize
                                },
                                t,
                            )
                        },
                    });
                }
            }
        }
    }
    fn sprite_uv(&self, id: u16) -> Option<[f32; 2]> {
        if self.assets.is_none() {
            if (240..=242).contains(&id) {
                return Some([64. + (id - 240) as f32 * 16., 224.]);
            }
            if let Some(uv) = crate::art_pack::base_fallback_uv(id) {
                return Some(uv);
            }
        }
        item_sprite(id)
    }
    fn held_sprite(&mut self, id: u16, center: [f32; 3], yaw: f32, scale: f32) {
        let [ox, oy] = self.sprite_uv(id).unwrap_or([128., 0.]);
        if self.assets.is_none() && oy < 128. {
            self.actor_cube(center, [0.07, scale, 0.05], [0.45, 0.3, 0.15], yaw);
            self.actor_cube(
                [center[0], center[1] + scale * 0.35, center[2]],
                if id == crate::held::AXE {
                    [scale * 0.45, scale * 0.35, 0.08]
                } else {
                    [scale * 0.85, 0.1, 0.08]
                },
                if id == crate::held::WOOD_PICK {
                    [0.55, 0.38, 0.2]
                } else {
                    [0.65, 0.68, 0.7]
                },
                yaw,
            );
            return;
        }
        for back in [false, true] {
            for k in if back {
                [0, 2, 1, 0, 3, 2]
            } else {
                [0, 1, 2, 0, 2, 3]
            } {
                let q = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]][k];
                let x = q[0] * scale;
                let y = q[1] * scale;
                let z = if back { -0.025 } else { 0.025 };
                let uv = [
                    (ox as f32 + 0.5 + (q[0] + 0.5) * 15.) / 256.,
                    (oy as f32 + 0.5 + (0.5 - q[1]) * 15.) / 128.,
                ];
                self.ui.push(Vertex {
                    p: [
                        center[0] + x * yaw.cos() + z * yaw.sin(),
                        center[1] + y,
                        center[2] - x * yaw.sin() + z * yaw.cos(),
                    ],
                    c: [1.; 3],
                    uv,
                });
            }
        }
    }
}

fn item_sprite(id: u16) -> Option<[f32; 2]> {
    Some(match id {
        240 => [128., 0.],
        241 => [144., 0.],
        242 => [160., 0.],
        20 => [176., 0.],
        32 => [192., 0.],
        33 => [208., 0.],
        37 => [224., 0.],
        30 => [128., 16.],
        15 => [144., 16.],
        14 => [176., 16.],
        34 => [192., 16.],
        35 => [208., 16.],
        36 => [224., 16.],
        _ => return crate::expansion::item_sprite(id),
    })
}

fn bed_geometry(o: &crate::objects::Object, cx: i32, cz: i32, original: bool) -> Vec<Vertex> {
    let mut out = Vec::new();
    let yaw = crate::lifestyle::bed_yaw(o.facing);
    let (c, s) = (yaw.cos(), yaw.sin());
    for half in 0..2 {
        let d = crate::lifestyle::bed_direction(o.facing);
        let cell = [o.p[0] + d[0] * half, o.p[1], o.p[2] + d[1] * half];
        if cell[0] / 16 != cx || cell[2] / 16 != cz {
            continue;
        }
        let mut boxes = vec![(
            [0., 3. / 16., half as f32],
            [1., 9. / 16., half as f32 + 1.],
            false,
        )];
        let z = if half == 0 { 0. } else { 29. / 16. };
        for x in [0., 13. / 16.] {
            boxes.push(([x, 0., z], [x + 3. / 16., 3. / 16., z + 3. / 16.], true));
        }
        for (lo, hi, leg) in boxes {
            for face in 0..6 {
                if !leg && ((half == 0 && face == 4) || (half == 1 && face == 5)) {
                    continue;
                }
                for k in [0, 1, 2, 0, 2, 3] {
                    let q = FACES[face][k];
                    let local = [
                        lo[0] + q[0] * (hi[0] - lo[0]),
                        lo[1] + q[1] * (hi[1] - lo[1]),
                        lo[2] + q[2] * (hi[2] - lo[2]),
                    ];
                    let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                    let uv = if original && leg && face != 2 && face != 3 {
                        let tile = if face < 2 { 1 } else { 0 };
                        let ox = 128. + (half * 3 + tile) as f32 * 16.;
                        let u = if face < 2 {
                            local[2] - half as f32
                        } else {
                            local[0]
                        };
                        [
                            (ox + 0.5 + u * 15.) / 256.,
                            (45.5 + (1. - q[1]) * 2.) / 128.,
                        ]
                    } else if original && !leg && face != 3 {
                        let tile = if face == 2 {
                            2
                        } else if face < 2 {
                            1
                        } else {
                            0
                        };
                        let ox = 128. + (half * 3 + tile) as f32 * 16.;
                        if face == 2 {
                            [
                                (ox + 0.5 + q[2] * 15.) / 256.,
                                (32.5 + (1. - q[0]) * 15.) / 128.,
                            ]
                        } else {
                            [
                                (ox + 0.5 + (if face < 2 { q[2] } else { t[0] }) * 15.) / 256.,
                                (39.5 + t[1] * 5.) / 128.,
                            ]
                        }
                    } else {
                        block_uv(if leg || face == 3 { 8 } else { 18 }, t)
                    };
                    out.push(Vertex {
                        p: [
                            o.p[0] as f32 + 0.5 + (local[0] - 0.5) * c + (local[2] - 0.5) * s,
                            o.p[1] as f32 + local[1],
                            o.p[2] as f32 + 0.5 - (local[0] - 0.5) * s + (local[2] - 0.5) * c,
                        ],
                        c: [[0.82, 0.72, 1., 0.55, 0.88, 0.7][face]; 3],
                        uv,
                    });
                }
            }
        }
    }
    out
}
impl Renderer {
    unsafe fn draw_rain(&mut self, w: &World, camera: [f32; 5], climate: u8) {
        self.ui.clear();
        let realm = crate::realms::realm(w);
        let width = if realm == 0 { 0.014 } else { 0.038 };
        let right = [camera[3].cos() * width, 0., camera[3].sin() * width];
        for (idx, (mut a, b)) in crate::lifestyle::rain_segments(
            w,
            camera,
            w.game_time * if realm == 0 { 1. } else { 0.21 },
        )
        .into_iter()
        .enumerate()
        {
            if climate == 1 && idx % 3 == 0 {
                continue;
            }
            if realm != 0 {
                a[1] = a[1].max(b[1] - 0.078);
            }
            if climate == 2 {
                a[0] += if realm == 0 { 0.12 } else { 0.025 };
            }
            let p = [
                [a[0] - right[0], a[1], a[2] - right[2]],
                [a[0] + right[0], a[1], a[2] + right[2]],
                [b[0] + right[0], b[1], b[2] + right[2]],
                [b[0] - right[0], b[1], b[2] - right[2]],
            ];
            for k in [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] {
                self.ui.push(Vertex {
                    p: p[k],
                    c: [[0.47, 0.64, 0.8], [1., 0.57, 0.22], [0.95, 0.99, 1.]][realm as usize],
                    uv: [-1., -1.],
                });
            }
        }
        (self.gl.Enable)(0x0be2);
        (self.gl.BlendFunc)(0x0302, 0x0303);
        (self.gl.DepthMask)(0);
        (self.gl.Uniform1f)(self.opacity, 0.7);
        (self.gl.BindBuffer)(0x8892, self.scratch);
        (self.gl.BufferData)(
            0x8892,
            (self.ui.len() * 32) as isize,
            self.ui.as_ptr() as _,
            0x88e0,
        );
        self.attribs();
        (self.gl.DrawArrays)(4, 0, self.ui.len() as i32);
        (self.gl.DepthMask)(1);
        (self.gl.Disable)(0x0be2);
        (self.gl.Uniform1f)(self.opacity, 1.);
        self.ui.clear();
    }
}

pub fn bed_self_test() {
    for facing in 0..4 {
        let mut w = crate::v010::arena();
        w.player = [10.5, 10., 10.5, 0., 0.];
        for z in 13..18 {
            for x in 13..18 {
                w.set(x, 9, z, 3);
            }
        }
        let d = crate::lifestyle::bed_direction(facing);
        w.player[3] = (d[0] as f32).atan2(-(d[1] as f32));
        w.place_object([15, 10, 15], 18).unwrap();
        let o = &w.objects[0];
        let mut verts = Vec::new();
        for z in 0..2 {
            for x in 0..2 {
                verts.extend(bed_geometry(o, x, z, true));
            }
        }
        assert_eq!(verts.len(), 204);
        let lo = verts.iter().map(|v| v.p[1]).fold(f32::INFINITY, f32::min);
        let hi = verts
            .iter()
            .map(|v| v.p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!((lo - 10.).abs() < 0.001 && (hi - 10. - 9. / 16.).abs() < 0.001);
        let mut pillow = 0;
        for v in &verts {
            if v.uv[0] > 208. / 256.
                && v.uv[0] < 224. / 256.
                && v.uv[1] > 32. / 128.
                && v.uv[1] < 48. / 128.
            {
                let along = (v.p[0] - 15.5) * d[0] as f32 + (v.p[2] - 15.5) * d[1] as f32;
                let expected = if v.uv[0] > 216. / 256. { 1.5 } else { 0.5 };
                assert!(
                    (along - expected).abs() < 0.001,
                    "pillow UV must be outer headend"
                );
                pillow += 1;
            }
        }
        assert_eq!(pillow, 6);
    }
    println!("V012_BED_MESH_16X32X9_LEGS4_PILLOW_OUTER_END_4FACING_CHUNK_BOUNDARY_PASS");
}

fn door_geometry(o: &crate::objects::Object, out: &mut Vec<Vertex>) {
    let (lo, hi) = o.door(false).bounds();
    for upper in 0..2 {
        for (face, corners) in FACES.iter().enumerate() {
            for k in [0, 1, 2, 0, 2, 3] {
                let q = corners[k];
                let t = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][k];
                out.push(Vertex {
                    p: std::array::from_fn(|i| {
                        o.p[i] as f32
                            + lo[i]
                            + q[i] * (hi[i] - lo[i])
                            + if i == 1 { upper as f32 } else { 0. }
                    }),
                    c: [[0.82, 0.72, 1., 0.55, 0.88, 0.7][face]; 3],
                    uv: block_uv(if upper == 0 { 19 } else { 27 }, t),
                });
            }
        }
    }
}

/// Clip-space visibility tests use the actual projection used by draw(), including edge intersections.
pub fn frustum_self_test() {
    let p = [64.5, 12., 64.5, 0., 0.];
    let f = crate::render_policy::Frustum(matrix(p, 4. / 3.));
    assert!(f.chunk(4, 2));
    assert!(!f.chunk(4, 7));
    assert!(!f.chunk(0, 4));
    assert!(!f.chunk(8, 4));
    assert!(f.chunk(4, 3));
    let mut p = p;
    p[3] = std::f32::consts::PI;
    let r = crate::render_policy::Frustum(matrix(p, 4. / 3.));
    assert!(r.chunk(4, 7));
    assert!(!r.chunk(4, 2));
    // A chunk containing any inside clip-space point must survive, for many pitch/yaw/aspect values.
    for aspect in [1., 4. / 3., 16. / 9.] {
        for yaw in [-3., -1.5, 0., 1.5, 3.] {
            for pitch in [-1.2, 0., 1.2] {
                let m = matrix([64.5, 12., 64.5, yaw, pitch], aspect);
                let f = crate::render_policy::Frustum(m);
                for z in 0..9 {
                    for x in 0..9 {
                        for y in [0., 8., 16., 32., 48.] {
                            let v = [x as f32 * 16. + 8., y, z as f32 * 16. + 8., 1.];
                            let q: [f32; 4] = std::array::from_fn(|row| {
                                (0..4).map(|k| m[k * 4 + row] * v[k]).sum()
                            });
                            if q[3] > 0. && (0..3).all(|i| q[i].abs() <= q[3]) {
                                assert!(f.chunk(x, z));
                                let pl = FrustumPlanes::from_matrix(m);
                                assert!(pl.box_visible(
                                    [v[0] - 0.1, v[1] - 0.1, v[2] - 0.1],
                                    [v[0] + 0.1, v[1] + 0.1, v[2] + 0.1],
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("V021_ACTUAL_PROJECTION_FRUSTUM_ROTATION_PITCH_ASPECT_EDGE_CONSERVATIVE_PASS");
}
impl Renderer {
    unsafe fn skies(&mut self, w: &World, camera: [f32; 5], weather: u8, light: f32) {
        use std::f32::consts::TAU;
        let time = w.game_time;
        let realm = crate::realms::realm(w);
        let phase = time * TAU / 600.;
        let day = (phase.sin() * 2. + 0.5).clamp(0., 1.);
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
            std::array::from_fn(|i| a[i] * (1. - t) + b[i] * t)
        };
        let mut high = mix([0.034, 0.047, 0.145], [0.12, 0.43, 0.81], day);
        let mut low = mix([0.16, 0.18, 0.34], [0.73, 0.89, 1.], day);
        low = mix(low, [1., 0.52, 0.29], (1. - phase.sin().abs() * 3.).max(0.));
        if realm == 1 {
            high = [0.16, 0.045, 0.20];
            low = [0.94, 0.32, 0.16];
        }
        if realm == 2 {
            high = mix(high, [0.04, 0.48, 0.56], 0.29);
            low = mix(low, [0.49, 0.92, 1.], 0.35);
        }
        if weather > 0 && realm != 1 {
            let c = if weather == 2 {
                [0.22, 0.28, 0.40]
            } else {
                [0.49, 0.60, 0.68]
            };
            high = mix(high, c, 0.55);
            low = mix(low, c, 0.68);
        }
        self.ui.clear();
        let mut panel = |points: [[f32; 2]; 4], a, b| {
            for k in [0, 1, 2, 0, 2, 3] {
                self.ui.push(Vertex {
                    p: [points[k][0], points[k][1], 0.],
                    uv: [-1., -1.],
                    c: if k < 2 { a } else { b },
                });
            }
        };
        let horizon = (-camera[4].tan() * 1.428).clamp(-2., 2.);
        panel(
            [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]],
            mix(high, low, ((horizon + 0.5) * 0.58).clamp(0., 1.)),
            low,
        );
        let aspect = self.width as f32 / self.height as f32;
        let mut billboard = |x: f32, y: f32, z: f32, sx: f32, sy: f32, color: [f32; 3]| {
            let f = x * camera[3].sin() - z * camera[3].cos();
            let depth = f * camera[4].cos() + y * camera[4].sin();
            if depth <= 0.05 {
                return;
            }
            let px = (x * camera[3].cos() + z * camera[3].sin()) * 1.428 / (depth * aspect);
            let py = (y * camera[4].cos() - f * camera[4].sin()) * 1.428 / depth;
            let (u, v) = (sx / (depth * aspect), sy / depth);
            if px.abs() > 1. + u || py.abs() > 1. + v {
                return;
            }
            panel(
                [
                    [px - u, py + v],
                    [px + u, py + v],
                    [px + u, py - v],
                    [px - u, py - v],
                ],
                color,
                color,
            );
        };
        if day < 0.95 && weather == 0 {
            for i in 1..=115 {
                let phi = i as f32 * 2.39996;
                let h = (i as f32 - 0.4) / 116.;
                let r = (1. - h * h).sqrt();
                let s = if i % 8 == 0 { 0.005 } else { 0.0026 };
                billboard(
                    phi.sin() * r,
                    h,
                    phi.cos() * r,
                    s,
                    s,
                    mix([0.83, 0.92, 1.], high, day),
                );
            }
        }
        if weather != 2 {
            let sign = if phase.sin() < 0. { -1. } else { 1. };
            let sun = if sign > 0. {
                [1., 0.91, 0.57]
            } else {
                [0.82, 0.94, 1.]
            };
            let sx = 0.53 * phase.cos() * sign;
            let sy = phase.sin() * sign;
            let sz = -0.848 * phase.cos() * sign;
            billboard(sx, sy, sz, 0.109, 0.109, mix(sun, low, 0.53));
            billboard(sx, sy, sz, 0.087, 0.087, sun);
            billboard(sx, sy, sz, 0.065, 0.065, mix(sun, [1.; 3], 0.65));
        }
        for i in 0..29 {
            let a = i as f32 * 2.398 + time * TAU / 600.;
            let (x, z) = (a.sin(), a.cos());
            let y = 0.18 + ((i * 47) % 17) as f32 * 0.04;
            let c = mix(
                low,
                if weather == 0 {
                    [1.; 3]
                } else {
                    [0.29, 0.31, 0.42]
                },
                if realm == 1 { 0.12 } else { light * 0.55 },
            );
            billboard(x, y, z, 0.13, 0.025, c);
            billboard(x, y + 0.034, z, 0.074, 0.018, c);
        }
        (self.gl.Disable)(0x0b71);
        (self.gl.Disable)(0x0b44);
        (self.gl.Uniform1f)(self.light, 1.);
        (self.gl.Uniform1f)(self.local_light, 0.);
        (self.gl.Uniform1f)(self.opacity, 1.);
        (self.gl.Uniform4fv)(self.fog, 1, [0.; 4].as_ptr());
        let identity = [
            1f32, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        (self.gl.UniformMatrix4fv)(self.mvp, 1, 0, identity.as_ptr());
        (self.gl.BindBuffer)(0x8892, self.scratch);
        (self.gl.BufferData)(
            0x8892,
            (self.ui.len() * 32) as isize,
            self.ui.as_ptr() as _,
            0x88e0,
        );
        self.attribs();
        (self.gl.DrawArrays)(4, 0, self.ui.len() as i32);
        self.ui.clear();
        (self.gl.Enable)(0x0b71);
        (self.gl.Enable)(0x0b44);
    }
}
impl Renderer {
    fn worn_model(&mut self, w: &World, walk: f32) {
        let yaw = -w.player[3];
        let (s, c) = yaw.sin_cos();
        let pt = |x: f32, y: f32, z: f32| {
            [
                w.player[0] + x * c + z * s,
                w.player[1] + y,
                w.player[2] - x * s + z * c,
            ]
        };
        for (i, item) in w.gear.worn.iter().enumerate() {
            if item.count == 0 {
                continue;
            }
            let color = crate::gear::METAL[crate::gear::material(*item)];
            let trim = color.map(|v| v * 0.55);
            match i {
                0 => {
                    self.actor_cube(pt(0., 1.73, 0.), [0.52, 0.18, 0.52], color, yaw);
                    self.actor_cube(pt(0., 1.64, 0.), [0.53, 0.04, 0.53], trim, yaw);
                    for k in [-1., 1.] {
                        self.actor_cube(pt(k * 0.24, 1.53, 0.035), [0.04, 0.2, 0.39], color, yaw);
                    }
                }
                1 => {
                    self.actor_cube(pt(0., 1.03, 0.), [0.485, 0.62, 0.268], color, yaw);
                    self.actor_cube(pt(0., 0.76, 0.), [0.492, 0.085, 0.28], trim, yaw);
                    self.actor_cube(
                        pt(0., 0.76, -0.15),
                        [0.10, 0.08, 0.03],
                        [1., 0.72, 0.25],
                        yaw,
                    );
                    for k in [-1., 1.] {
                        self.actor_cube(pt(k * 0.342, 1.30, 0.), [0.25, 0.16, 0.26], color, yaw);
                    }
                }
                2 | 3 => {
                    for k in [-1., 1.] {
                        let a = k * walk.sin() * 0.48;
                        let (sn, cs) = a.sin_cos();
                        let start = self.ui.len();
                        let (y, size) = if i == 2 {
                            (0.47, [0.234, 0.422, 0.246])
                        } else {
                            (0.123, [0.241, 0.232, 0.28])
                        };
                        self.actor_cube(
                            [k * 0.113, y, if i == 3 { -0.015 } else { 0. }],
                            size,
                            color,
                            0.,
                        );
                        for v in &mut self.ui[start..] {
                            let [x, y, z] = v.p;
                            v.p = pt(
                                x,
                                0.675 + (y - 0.675) * cs - z * sn,
                                (y - 0.675) * sn + z * cs,
                            );
                        }
                    }
                }
                _ => {
                    let (x, h, z) = if w.gear.guard {
                        (0.14, 1.11, -0.45)
                    } else {
                        (0.50, 0.77, -0.19)
                    };
                    self.actor_cube(pt(x, h, z), [0.49, 0.74, 0.085], [0.4, 0.21, 0.11], yaw);
                    self.actor_cube(
                        pt(x, h, z - 0.047),
                        [0.095, 0.735, 0.018],
                        [0.68, 0.75, 0.78],
                        yaw,
                    );
                }
            }
        }
    }
    fn guard_view(&mut self, raised: bool) {
        let (x, y) = if raised { (-0.34, 1.44) } else { (-0.7, 1.03) };
        let yaw = 0.39f32;
        for n in -2..=2 {
            let dx = n as f32 * 0.108;
            self.actor_cube(
                [x + dx * yaw.cos(), y, -1.23 - dx * yaw.sin()],
                [0.106, 0.69, 0.05],
                if n % 2 == 0 {
                    [0.54, 0.29, 0.13]
                } else {
                    [0.65, 0.38, 0.17]
                },
                yaw,
            );
        }
        for dy in [-0.35, 0., 0.35] {
            self.actor_cube(
                [x, y + dy, -1.20],
                [0.56, 0.052, 0.06],
                [0.63, 0.72, 0.77],
                yaw,
            );
        }
        self.actor_cube([x, y, -1.18], [0.065, 0.70, 0.045], [0.68, 0.78, 0.81], yaw);
        self.actor_cube([x, y, -1.13], [0.085; 3], [0.93, 0.63, 0.14], yaw);
    }
    fn bow_view(&mut self, q: f32) {
        let x = 0.48 - 0.29 * q;
        let y = 1.45 + 0.16 * q;
        for side in [-1., 1.] {
            for i in 0..=12 {
                let t = i as f32 / 12.;
                let h = t * (0.49 - q * 0.07);
                self.actor_cube(
                    [
                        x + 0.042 * t,
                        y + h * side,
                        -1.33 + t * t * (0.29 + q * 0.08),
                    ],
                    [0.036, 0.048, 0.06],
                    if i < 3 {
                        [0.4, 0.24, 0.12]
                    } else if i == 12 {
                        [1., 0.75, 0.32]
                    } else {
                        [0.72, 0.4, 0.19]
                    },
                    0.22,
                );
            }
            for i in 0..=32 {
                let t = i as f32 / 32.;
                self.actor_cube(
                    [
                        x + 0.042 * t,
                        y + t * side * (0.49 - q * 0.07),
                        -1.04 + q * (0.4 - 0.32 * t),
                    ],
                    [0.008, 0.018, 0.017],
                    [0.95, 0.92, 0.8],
                    0.,
                );
            }
        }
        if q > 0. {
            self.actor_cube(
                [x - 0.03, y, -1.58 + q * 0.4],
                [0.022, 0.022, 1.12],
                [0.89, 0.64, 0.36],
                0.,
            );
            self.actor_cube(
                [x - 0.03, y, -2.14 + q * 0.4],
                [0.047, 0.047, 0.10],
                [0.8, 0.87, 0.95],
                0.,
            );
        }
    }
}
