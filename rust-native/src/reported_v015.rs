use crate::{bag::Stack, world::World};
pub fn self_test(dir: &std::path::Path) -> std::io::Result<()> {
    assert!(!crate::content::opaque(6));
    assert!(crate::content::opaque(3));
    for id in [19, 25, 27, 28] {
        assert!(crate::content::solid(id));
    }
    let mut w = crate::v010::arena();
    w.actors.clear();
    w.creative = false;
    w.bag.slots.fill(Stack::default());
    w.player = [65.5, 10., 65.5, 0., 0.];
    w.place_object([61, 10, 61], 19).unwrap();
    let i = w.object_at([61, 11, 61]).unwrap();
    assert!(w.blocked([61.5, 10., 61.1]));
    w.toggle_door(i).unwrap();
    assert!(!w.blocked([61.6, 10., 61.5]));
    assert!(w.blocked([61.1, 10., 61.5]));
    w.toggle_door(i).unwrap();
    assert!(w.blocked([61.5, 10., 61.1]));
    w.set(70, 10, 70, 23);
    w.set(71, 10, 70, 20);
    w.set(72, 10, 70, 21);
    w.set(73, 10, 70, 22);
    for _ in 0..40 {
        w.tick_fluids(0.25);
    }
    assert!(crate::water::is(w.get(71, 10, 70)));
    assert!(!w.lights.contains(&[71, 10, 70]));
    assert_eq!(w.bag.total(20), 1);
    assert!(crate::water::is(w.get(72, 10, 70)));
    assert!(crate::water::is(w.get(73, 10, 70)));
    let h = crate::actors::relative_head(-179f32.to_radians(), 179f32.to_radians());
    assert!((h - 2f32.to_radians()).abs() < 0.0001);
    let yaw = crate::actors::turn_toward(179f32.to_radians(), -179f32.to_radians(), 0.01);
    assert!(
        (crate::actors::relative_head(yaw, 179f32.to_radians()) - 2f32.to_radians()).abs() < 0.0001
    );
    let path = dir.join("v015-water-door.bin");
    w.save(&path)?;
    let next = World::load(&path)?;
    assert_eq!(next.bag, w.bag);
    assert_eq!(next.blocks, w.blocks);
    println!("V015_WATER_WASH_TORCH_PLANTS_NOITEMLOSS_OPEN_DOOR_PANEL_COLLISION_LEAF_OCCLUSION_HEAD_WRAP_SAVE_PASS");
    Ok(())
}

pub fn fixture(w: &mut World, name: &str) {
    let actor = World::generate(4040).actors[0].clone();
    *w = crate::v010::arena();
    w.creative = true;
    w.actors.clear();
    w.player = [60.5, 10., 65.5, 0., -0.15];
    match name {
        "villager" => {
            let mut a = actor;
            a.kind = 2;
            a.health = 20;
            a.pos = [60.5, 10., 61.5];
            a.yaw = std::f32::consts::PI;
            a.walk = 0.;
            w.actors.push(a);
        }
        "zombie" => {
            let mut a = actor;
            a.kind = 3;
            a.health = 20;
            a.pos = [60.5, 10., 61.5];
            a.yaw = std::f32::consts::PI;
            a.walk = 0.;
            w.actors.push(a);
        }
        "leaves" => {
            for x in 58..=62 {
                for y in 10..=13 {
                    w.set(x, y, 61, 6);
                    w.set(x, y, 60, 3);
                }
            }
        }
        "dooropen" | "doorclosed" => {
            w.place_object([60, 10, 61], 19).unwrap();
            if name == "dooropen" {
                let i = w.object_at([60, 10, 61]).unwrap();
                w.toggle_door(i).unwrap();
            }
        }
        "watertorch" => {
            w.set(60, 10, 60, 23);
            w.set(61, 10, 60, 20);
            w.set(62, 10, 60, 21);
            w.player = [63.5, 12., 66.5, -0.35, -0.5];
        }
        _ => {}
    }
}
