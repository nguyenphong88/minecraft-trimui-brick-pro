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
        let pixels = atlas(&crate::skin::Skin::builtin(0));
        (gl.TexImage2D)(
            0x0de1,
            0,
            0x1908,
            256,
            256,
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

                    if matches!(id, 21 | 22 | 24) {
                        let tile = match id {
                            21 => 171,
                            22 => 172,
                            _ => 173,
                        };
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
                                    c: [0.92; 3],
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
                            if (id < 16 || id == 62 || fluid)
                                && (crate::content::opaque(next)
                                    || crate::foliage::leaf(id) && crate::foliage::leaf(next)
                                    || fluid && crate::water::is(next))
                            {
                                continue;
                            }
                            let shade = [0.82, 0.72, 1., 0.52, 0.86, 0.66][face]
                                * if id == 20 { 1.8 } else { 1. };
                            let tile = match (id, face) {
                                (62, _) => 6,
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
                                (61, _) => crate::farming::texture(w, [x, y, z]) as u8,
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
                                let uv = block_uv(tile as usize, t);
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
            if o.kind == 19 && o.p[0] / 16 == cx && o.p[2] / 16 == cz {
                vertices.extend(door_geometry(o));
            }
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
        let daylight = daylight * if ui.settings.rain { 0.82 } else { 1. };
        let daylight = daylight
            * w.sleep
                .as_ref()
                .map(|s| 1. - ((s.elapsed - 3.) / 2.).clamp(0., 0.95))
                .unwrap_or(1.);

        let viewpoint = w.camera_pose(ui.settings.camera_mode());
        let view_projection = matrix(viewpoint, self.width as f32 / self.height as f32);
        let frustum = crate::render_policy::Frustum(view_projection);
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
            [0.; 4]
        };
        if submerged != was_submerged {
            println!(
                "WATER_VIEW underwater={} fog_end={}",
                submerged,
                if fog[3] > 0. { 1. / fog[3] } else { 0. }
            );
        }
        if submerged {
            (self.gl.ClearColor)(fog[0], fog[1], fog[2], 1.);
        } else {
            (self.gl.ClearColor)(0.46 * daylight, 0.71 * daylight, 0.91 * daylight, 1.);
        }

        (self.gl.Clear)(0x4000 | 0x100);
        (self.gl.Enable)(0x0b71);
        (self.gl.Enable)(0x0b44);
        (self.gl.UseProgram)(self.program);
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
        (self.gl.Uniform1f)(self.uv_scale, 0.5);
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
        for (i, actor) in w.actors.iter().enumerate() {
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
            for n in 0..6 {
                let phase = n as f32 * 1.047 + age * 2.;
                self.actor_cube(
                    [
                        p[0] + phase.sin() * age * 0.25,
                        p[1] + 0.2 - age * 0.7,
                        p[2] + phase.cos() * age * 0.25,
                    ],
                    [0.07, 0.012, 0.07],
                    [0.24, 0.48, 0.12],
                    phase,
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
                self.held_geometry(d.stack.id as u8, pos, d.age as f32 / 20. * 1.4, 0.18);
            }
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
        if ui.settings.rain {
            self.draw_rain(w, viewpoint);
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
                self.firstperson_arm(ui.swing, ui.held);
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
                "BRICKRUST 0.24 W{} {} FPS {}",
                ui.slot + 1,
                if w.creative { "CREATIVE" } else { "SURVIVAL" },
                ui.fps
            ),
            [1., 1., 1.],
            1.3,
        );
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
        if ui.menu == Menu::None {
            self.text(
                10.,
                48.,
                "Y BAG  L/R BLOCK  L+R RUN  START MENU",
                [1., 1., 1.],
                1.0,
            );
        }
        if ui.menu == Menu::None {
            self.text(
                10.,
                61.,
                &format!(
                    "XYZ {:.0} {:.0} {:.0}  CHUNKS {}/576",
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
        if ui.menu == Menu::None {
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
                    self.text(130., 250., label, [1., 0.9, 0.5], 1.1);
                }
            }
        }
        if ui.menu == Menu::None {
            let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
            if let Some(i) =
                w.actor_target(eye, crate::world::direction(w.player[3], w.player[4]), 3.2)
            {
                let a = &w.actors[i];
                self.rect(166., 226., 180., 18., [0.08, 0.12, 0.13]);
                self.text(
                    172.,
                    230.,
                    &format!("{} HP {}", a.name(), a.health),
                    [1., 0.85, 0.4],
                    1.1,
                );
            }
        }
        match ui.menu {
            Menu::None => {}
            Menu::Help => {
                self.rect(39., 65., 434., 250., [0.06, 0.10, 0.14]);
                let lines = [
                    "BRICKRUST CONTROLS",
                    "LEFT STICK MOVE  DPAD EMOTES  RIGHT LOOK",
                    "A JUMP  HOLD X MINE / ATTACK  B PLACE",
                    "L/R HOTBAR Y BAG SELECT+R CAMERA",
                    "IN BAG: A MOVE  X HALF / PLACE ONE",
                    "BAG:Y QUICKMOVE R SWAP / GATHER CURSOR",
                    "CRAFT: UP/DOWN CHOOSE  A CRAFT",
                    "L/R SELECT HOTBAR   B CLOSE MENU",
                    "WORKBENCH MUST BE PLACED NEARBY",
                    "L+R HOLD RUN   START PAUSE / SETTINGS",
                    "START + SELECT 2S SAVE AND EXIT",
                    "NIGHT: GUARDS ATTACK IN SURVIVAL",
                ];
                for (i, l) in lines.iter().enumerate() {
                    self.text(51., 77. + i as f32 * 18., l, [0.96, 0.97, 0.93], 1.2)
                }
            }
            Menu::Catalog => {
                self.rect(39., 54., 434., 266., [0.06, 0.1, 0.14]);
                self.text(
                    50.,
                    65.,
                    &format!(
                        "CATALOG {}/{} - A GIVE - B CLOSE",
                        1 + ui.cursor / 36,
                        (crate::bag::CATALOG.len() + 35) / 36
                    ),
                    [1.; 3],
                    1.1,
                );
                let page = ui.cursor / 36;
                for (local, id) in crate::bag::CATALOG
                    .iter()
                    .skip(page * 36)
                    .take(36)
                    .enumerate()
                {
                    let i = local + page * 36;
                    let x = 54. + (local % 9) as f32 * 45.;
                    let y = 90. + (local / 9) as f32 * 44.;
                    self.rect(
                        x,
                        y,
                        41.,
                        40.,
                        if i == ui.cursor {
                            [0.35, 0.65, 0.22]
                        } else {
                            [0.14, 0.19, 0.23]
                        },
                    );
                    self.item_icon(x + 8., y + 3., 24., 22., *id as usize);
                    self.text(
                        x + 4.,
                        y + 28.,
                        &w.owned_count(*id).to_string(),
                        [1.; 3],
                        1.,
                    );
                }
                self.text(
                    50.,
                    277.,
                    crate::bag::name(
                        crate::bag::CATALOG[ui.cursor.min(crate::bag::CATALOG.len() - 1)],
                    ),
                    [1.; 3],
                    1.2,
                );
                self.text(
                    50.,
                    298.,
                    &format!(
                        "OWNED {}  MAX {}  SLOT {}",
                        w.owned_count(
                            crate::bag::CATALOG[ui.cursor.min(crate::bag::CATALOG.len() - 1)]
                        ),
                        crate::bag::limit(
                            crate::bag::CATALOG[ui.cursor.min(crate::bag::CATALOG.len() - 1)]
                        ),
                        w.bag.hotbar + 1
                    ),
                    [0.7, 0.85, 0.95],
                    1.0,
                );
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
            Menu::Inventory if w.bag.enabled => {
                self.rect(39., 54., 434., 266., [0.06, 0.1, 0.14]);
                self.text(50., 65., "INVENTORY 36 SLOTS / HOTBAR 9", [1.; 3], 1.2);
                for i in 0..36 {
                    let st = w.bag.slots[i];
                    let x = 54. + (i % 9) as f32 * 45.;
                    let y = 90. + (i / 9) as f32 * 44.;
                    self.rect(
                        x,
                        y,
                        41.,
                        40.,
                        if i == ui.cursor {
                            [0.35, 0.65, 0.22]
                        } else if i < 9 {
                            [0.30, 0.27, 0.19]
                        } else {
                            [0.14, 0.19, 0.23]
                        },
                    );
                    self.item_icon(x + 8., y + 3., 24., 22., st.id as usize);
                    self.tool_bar(x + 4., y + 25., 33., st);
                    if st.count > 0 {
                        self.text(x + 4., y + 28., &st.count.to_string(), [1.; 3], 1.1);
                    }
                }
                let st = w.bag.slots[ui.cursor.min(35)];
                self.text(
                    51.,
                    269.,
                    &format!(
                        "{}  {}  WEAR {}",
                        crate::bag::name(st.id),
                        st.count,
                        st.wear
                    ),
                    [1.; 3],
                    1.1,
                );
                self.text(
                    51.,
                    283.,
                    &format!(
                        "CURSOR {} x{}",
                        crate::bag::name(w.bag.cursor.id),
                        w.bag.cursor.count
                    ),
                    [1., 0.8, 0.4],
                    1.0,
                );
                self.text(
                    51.,
                    297.,
                    if w.creative {
                        "A MOVE X HALF Y QUICK R SWAP/GATHER L CAT B BACK"
                    } else {
                        "A MOVE X HALF Y QUICK R SWAP/GATHER L CRAFT B BACK"
                    },
                    [0.7, 0.85, 0.95],
                    0.95,
                );
            }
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
            Menu::CraftGrid => {
                self.rect(39., 54., 434., 266., [0.12, 0.13, 0.14]);
                let width = w.grid_width();
                self.text(
                    51.,
                    65.,
                    if width == 3 {
                        "CRAFTING TABLE 3X3"
                    } else {
                        "CRAFTING 2X2 - PLACE WORKBENCH FOR 3X3"
                    },
                    [1.; 3],
                    1.1,
                );
                for i in 0..10 {
                    let (x, y) = if i < 9 {
                        (60. + (i % 3) as f32 * 31., 86. + (i / 3) as f32 * 31.)
                    } else {
                        (209., 117.)
                    };
                    let valid = i == 9 || i % 3 < width && i / 3 < width;
                    self.rect(
                        x,
                        y,
                        29.,
                        29.,
                        if i == ui.cursor {
                            [0.55, 0.7, 0.25]
                        } else if valid {
                            [0.4; 3]
                        } else {
                            [0.17; 3]
                        },
                    );
                    let st = if i == 9 {
                        w.grid.output(width).unwrap_or_default()
                    } else {
                        w.grid.cells[i]
                    };
                    self.item_icon(x + 5., y + 2., 19., 17., st.id as usize);
                    if st.count > 0 {
                        self.text(x + 2., y + 20., &st.count.to_string(), [1.; 3], 0.9);
                    }
                }
                self.text(165., 126., ">", [1.; 3], 2.);
                self.text(265., 87., "A MOVE / CRAFT", [1.; 3], 1.);
                self.text(265., 104., "X HALF / ONE", [1.; 3], 1.);
                self.text(265., 121., "R OUTPUT TO BAG", [1.; 3], 1.);
                self.text(265., 138., "L RECIPE BOOK", [1.; 3], 1.);
                self.text(265., 155., "Y BAG  B CLOSE", [1.; 3], 1.);
                for i in 0..36 {
                    let x = 54. + (i % 9) as f32 * 45.;
                    let y = 191. + (i / 9) as f32 * 27.;
                    let st = w.bag.slots[i];
                    self.rect(
                        x,
                        y,
                        41.,
                        25.,
                        if ui.cursor == i + 10 {
                            [0.55, 0.7, 0.25]
                        } else {
                            [0.25; 3]
                        },
                    );
                    self.item_icon(x + 5., y + 2., 18., 17., st.id as usize);
                    if st.count > 0 {
                        self.text(x + 25., y + 15., &st.count.to_string(), [1.; 3], 0.8);
                    }
                }
                self.text(
                    52.,
                    303.,
                    &format!(
                        "CURSOR {} x{} - GRID ITEMS SAVED",
                        crate::bag::name(w.bag.cursor.id),
                        w.bag.cursor.count
                    ),
                    [1., 0.8, 0.4],
                    0.9,
                );
            }
            Menu::Craft => {
                self.rect(39., 52., 434., 270., [0.06, 0.10, 0.14]);
                self.text(
                    53.,
                    64.,
                    "CRAFTING   A CRAFT   X BAG   B CLOSE",
                    [1., 1., 1.],
                    1.2,
                );
                let start = ui.cursor.saturating_sub(9);
                for (i, index) in crate::content::CRAFT_BOOK
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(10)
                {
                    let recipe = &RECIPES[*index];
                    let y = 87. + (i - start) as f32 * 18.;
                    if i == ui.cursor {
                        self.rect(50., y - 2., 410., 17., [0.30, 0.34, 0.21])
                    }
                    self.text(
                        57.,
                        y,
                        recipe.name,
                        if w.craft_ready(*index).is_ok() {
                            [0.7, 0.95, 0.6]
                        } else {
                            [0.65, 0.67, 0.69]
                        },
                        1.25,
                    );
                    self.text(
                        300.,
                        y,
                        if recipe.bench {
                            if w.has_bench() {
                                "BENCH OK"
                            } else {
                                "NO BENCH"
                            }
                        } else {
                            "BY HAND"
                        },
                        [0.7, 0.76, 0.8],
                        1.1,
                    );
                }
                let recipe = &RECIPES[crate::content::CRAFT_BOOK
                    [ui.cursor.min(crate::content::CRAFT_BOOK.len() - 1)]];
                let cost = recipe
                    .cost
                    .iter()
                    .map(|(id, n)| {
                        format!(
                            "{} {}/{}",
                            crate::bag::name(*id as u16),
                            if w.bag.enabled {
                                w.bag.total(*id as u16)
                            } else {
                                w.inventory.get(*id as usize).copied().unwrap_or(0)
                            },
                            n
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" + ");
                self.text(53., 281., &cost, [1., 0.86, 0.48], 1.1);
                self.text(
                    53.,
                    300.,
                    w.craft_ready(
                        crate::content::CRAFT_BOOK
                            [ui.cursor.min(crate::content::CRAFT_BOOK.len() - 1)],
                    )
                    .err()
                    .unwrap_or("READY - PRESS A"),
                    [0.9, 0.93, 0.89],
                    1.0,
                );
            }
            Menu::Worlds => {
                self.rect(65., 70., 382., 234., [0.06, 0.10, 0.14]);
                self.text(84., 87., "WORLD SLOTS - A OPEN  B BACK", [1., 1., 1.], 1.4);
                for n in 0..3 {
                    let y = 130. + n as f32 * 40.;
                    if n == ui.cursor {
                        self.rect(82., y - 5., 348., 29., [0.30, 0.35, 0.2])
                    }
                    self.text(
                        95.,
                        y,
                        &format!(
                            "WORLD {} {}",
                            n + 1,
                            if ui.slot as usize == n {
                                "CURRENT"
                            } else {
                                "OPEN / CREATE"
                            }
                        ),
                        [0.95, 0.96, 0.92],
                        1.4,
                    )
                }
                self.text(
                    84.,
                    266.,
                    "SEPARATE SAVES - YOUR OLD WORLD IS KEPT",
                    [0.8, 0.86, 0.9],
                    1.0,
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
                            "LARGE CHEST 54 SLOTS"
                        } else {
                            "CHEST 27 SLOTS"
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
                            85. + (i / 9) as f32 * if n == 54 { 20. } else { 29. }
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
                        self.item_icon(x + 5., y + 2., 21., 17., st.id as usize);
                        if st.count > 0 {
                            self.text(x + 25., y + 17., &st.count.to_string(), [1.; 3], 0.8);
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
                self.text(52., 176., "BAG / HOTBAR", [1.; 3], 0.9);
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
                        self.text(x + 24., y + 15., &st.count.to_string(), [1.; 3], 0.8);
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
            Menu::Pause => {
                self.rect(88., 70., 336., 252., [0.06, 0.10, 0.14]);
                self.text(117., 87., "PAUSED", [1., 1., 1.], 1.8);
                let mode = format!("MODE: {}", if w.creative { "CREATIVE" } else { "SURVIVAL" });
                let choices = [
                    "RESUME",
                    "SAVE NOW",
                    &mode,
                    "RETURN HOME",
                    "WORLDS",
                    "SAVE AND EXIT",
                    "SETTINGS",
                    ui.settings.camera_label(),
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
        if !ui.toast.is_empty() {
            let width = (ui.toast.len() as f32 * 6. * 1.15 + 12.).min(500.);
            self.rect((512. - width) / 2., 307., width, 18., [0.13, 0.17, 0.12]);
            self.text(
                (512. - width) / 2. + 6.,
                311.,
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

    fn actor_cube(&mut self, center: [f32; 3], size: [f32; 3], color: [f32; 3], yaw: f32) {
        let (c, s) = (yaw.cos(), yaw.sin());
        for (face, corners) in FACES.iter().enumerate() {
            let shade = [0.82, 0.72, 1., 0.55, 0.88, 0.7][face];
            for k in [0, 1, 2, 0, 2, 3] {
                let v = corners[k];
                let x = (v[0] - 0.5) * size[0];
                let z = (v[2] - 0.5) * size[2];
                self.ui.push(Vertex {
                    p: [
                        center[0] + x * c + z * s,
                        center[1] + (v[1] - 0.5) * size[1],
                        center[2] - x * s + z * c,
                    ],
                    c: color.map(|n| n * shade),
                    uv: [-1., -1.],
                });
            }
        }
    }
    fn actor_body(
        &mut self,
        a: &crate::actors::Actor,
        player: [f32; 5],
        hit: f32,
        head: Option<f32>,
    ) {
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
            self.new_creature(a, player, hit);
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
        if let Some([ox, oy]) = item_sprite(id as u8) {
            if self.assets.is_some() {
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
        self.water_frame = usize::MAX;
        (self.gl.BindTexture)(0x0de1, self.texture);
        (self.gl.TexImage2D)(
            0x0de1,
            0,
            0x1908,
            256,
            256,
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
    fn new_creature(&mut self, a: &crate::actors::Actor, player: [f32; 5], hit: f32) {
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
            let turn = (look - yaw)
                .sin()
                .atan2((look - yaw).cos())
                .clamp(-0.7, 0.7);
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
            for (i, x) in [-0.3375, 0.3375].iter().enumerate() {
                let angle = if a.kind == 2 {
                    -0.9
                } else if a.cooldown > 0.8 {
                    -1.2
                } else if i == 0 {
                    -gait
                } else {
                    gait
                };
                self.rig_box(
                    a,
                    [*x, 1., 0.],
                    [0.225, 0.675, 0.225],
                    if i == 0 { [40., 16.] } else { [32., 48.] },
                    [4., 12., 4.],
                    slot,
                    angle,
                    1.3375,
                    yaw,
                    tint,
                );
            }
            if a.kind == 2 {
                self.rig_box(
                    a,
                    [0., 1.43, -0.28],
                    [0.11, 0.22, 0.15],
                    [0., 0.],
                    [2., 4., 2.],
                    slot,
                    0.,
                    0.,
                    yaw,
                    tint,
                );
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
                let x = if i % 2 == 0 { -0.2 } else { 0.2 };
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
    fn firstperson_arm(&mut self, swing: f32, held: u8) {
        let arc = (swing / crate::hand_animation::DURATION * std::f32::consts::PI).sin();
        // BedrockfirstpersoncontrollerhidesrightArm/rightSleeve forordinaryitems.

        if held != 0 {
            let (shift, angles) = crate::hand_animation::first_person(swing, true);
            let center = [0.62, 1.24, -1.35];
            let yaw = -0.45f32;
            let size = 0.34 * 1.8;
            let pivot = if item_sprite(held).is_some() {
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
            for v in &mut self.ui[start..] {
                let q = std::array::from_fn::<_, 3, _>(|i| v.p[i] - pivot[i]);
                v.p = std::array::from_fn(|row| {
                    pivot[row]
                        + movement[row]
                        + (0..3).map(|k| delta[row * 4 + k] * q[k]).sum::<f32>()
                });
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
        let mut a = crate::actors::Actor {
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
        a.pos = [0.35, 0., -3.];
        let slim = self.player_skin.slim;
        let arm = if slim { 3. } else { 4. };
        let yaw = std::f32::consts::PI;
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
                if sit { -1.4 } else { 0. },
                0.675,
                yaw,
                [1.; 3],
            );
            let angle = match emote.0 {
                0 => {
                    if i == 0 {
                        -2.2 + wave
                    } else {
                        0.
                    }
                }
                1 => -2.8 + wave,
                2 => {
                    if i == 0 {
                        -1.55
                    } else {
                        0.
                    }
                }
                _ => 0.,
            };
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
                if sit { -1.4 } else { 0. },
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
                23 => {
                    if (px + py / 3) % 8 == 0 {
                        1.18
                    } else {
                        0.9
                    }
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
        (self.gl.Uniform1f)(self.uv_scale, 0.5);
    }
    unsafe fn animate_water(&mut self, time: f32) {
        let f = ((time * 10.) as usize) % 32;
        if f == self.water_frame {
            return;
        }
        if let Some(p) = &self.assets {
            for (i, tile) in [(0, 23usize), (1, 31usize)] {
                let offset = (i * 32 + f) * 1024;
                let local = tile - 16;
                let x = 192 + (local % 4) * 16;
                let y = 64 + (local / 4) * 16;
                (self.gl.TexSubImage2D)(
                    0x0de1,
                    0,
                    x as i32,
                    y as i32,
                    16,
                    16,
                    0x1908,
                    0x1401,
                    p.water[offset..offset + 1024].as_ptr() as _,
                );
            }
        }
        self.water_frame = f;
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
        for p in &w.lights {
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
    fn held_geometry(&mut self, id: u8, center: [f32; 3], yaw: f32, scale: f32) {
        if id == 0 {
            return;
        }
        if item_sprite(id).is_some() {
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
            crate::content::boxes(if id == 38 { 45 } else { id })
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
                    (47..=60, _) => crate::expansion::block_tile(id, face).unwrap() as u8,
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
                            block_uv(tile as usize, t)
                        },
                    });
                }
            }
        }
    }
    fn held_sprite(&mut self, id: u8, center: [f32; 3], yaw: f32, scale: f32) {
        let [ox, oy] = item_sprite(id).unwrap_or([128., 0.]);
        if self.assets.is_none() {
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

fn item_sprite(id: u8) -> Option<[f32; 2]> {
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
    unsafe fn draw_rain(&mut self, w: &World, camera: [f32; 5]) {
        self.ui.clear();
        let right = [camera[3].cos() * 0.014, 0., camera[3].sin() * 0.014];
        for (a, b) in crate::lifestyle::rain_segments(w, camera, w.game_time) {
            let p = [
                [a[0] - right[0], a[1], a[2] - right[2]],
                [a[0] + right[0], a[1], a[2] + right[2]],
                [b[0] + right[0], b[1], b[2] + right[2]],
                [b[0] - right[0], b[1], b[2] - right[2]],
            ];
            for k in [0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] {
                self.ui.push(Vertex {
                    p: p[k],
                    c: [0.47, 0.64, 0.8],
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

fn door_geometry(o: &crate::objects::Object) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(72);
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
    out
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
                            }
                        }
                    }
                }
            }
        }
    }
    println!("V021_ACTUAL_PROJECTION_FRUSTUM_ROTATION_PITCH_ASPECT_EDGE_CONSERVATIVE_PASS");
}
