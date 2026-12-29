use crate::world::World;
pub const WOOD_PICK: u16 = 240;
pub const STONE_PICK: u16 = 241;
pub const AXE: u16 = 242;
pub fn selected(w: &World, action: bool) -> u16 {
    if w.bag.enabled {
        return w.bag.active().id;
    }
    if action {
        let eye = [w.player[0], w.player[1] + 1.62, w.player[2]];
        let aim = crate::world::direction(w.player[3], w.player[4]);
        if w.actor_target(eye, aim, 3.2).is_some() {
            return if w.tools[2] > 0 { AXE } else { 0 };
        }
        if let Some((p, _)) = w.ray(eye, aim) {
            let b = w.get(p[0], p[1], p[2]);
            if matches!(b, 3 | 7 | 11 | 12 | 13) {
                return if w.tools[1] > 0 {
                    STONE_PICK
                } else if w.tools[0] > 0 {
                    WOOD_PICK
                } else {
                    0
                };
            }
            if matches!(b, 5 | 8 | 9) && w.tools[2] > 0 {
                return AXE;
            }
        }
        return 0;
    }
    if w.creative || w.inventory[w.selected as usize] > 0 {
        w.selected as u16
    } else {
        0
    }
}
pub fn self_test() {
    let mut w = World::generate(4040);
    w.actors.clear();
    w.player = [48.5, 30., 48.5, 0., 0.];
    for y in 30..34 {
        for z in 44..49 {
            w.set(48, y, z, 0);
        }
    }
    w.tools = [60, 140, 100];
    w.selected = 20;
    w.inventory[20] = 2;
    assert_eq!(selected(&w, false), 20);
    w.inventory[20] = 0;
    assert_eq!(selected(&w, false), 0);
    w.set(48, 31, 46, 3);
    assert_eq!(selected(&w, true), STONE_PICK);
    w.tools[1] = 0;
    assert_eq!(selected(&w, true), WOOD_PICK);
    w.tools[0] = 0;
    assert_eq!(selected(&w, true), 0);
    w.set(48, 31, 46, 5);
    assert_eq!(selected(&w, true), AXE);
    w.set(40, 30, 40, 20);
    assert!(w.lights.contains(&[40, 30, 40]));
    w.set(40, 30, 40, 0);
    assert!(!w.lights.contains(&[40, 30, 40]));
    w.set(42, 30, 40, 10);
    assert!(w.lights.contains(&[42, 30, 40]));
    let mut f = World::generate(4040);
    f.actors.clear();
    f.player = [48.5, 30., 48.5, 0., 0.];
    f.set(48, 29, 45, 3);
    f.place_object([48, 30, 45], 17).unwrap();
    assert_eq!(f.objects.last().unwrap().front_face(), 4);
    println!("BRICKRUST_HELD_SELECTED_ITEM_EMPTY_HAND_CONTEXT_TOOL_NO_AUTO_AXE_PASS");
}
