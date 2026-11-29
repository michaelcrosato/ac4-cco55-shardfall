//! Touch play's assists (bindings.toml `[touch]`, `game::b::TOUCH`): they act only while the
//! app holds the touch bit, so pad and keyboard play is what it always was.

mod common;

use blacktap::drydock::stations;
use blacktap::game::{BlackTap, Body, b};
use glam::{Vec2, Vec3};
use pav_core::{InputFrame, Sim};

const SCENE: &str = "blacktap/drydock";

fn game(sim: &Sim) -> &BlackTap {
    sim.play().and_then(|g| g.get::<BlackTap>()).expect("the Black Tap game")
}

fn game_mut(sim: &mut Sim) -> &mut BlackTap {
    sim.state.play.as_mut().and_then(|g| g.get_mut::<BlackTap>()).expect("the Black Tap game")
}

fn idle(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step(&InputFrame::default());
    }
}

fn stand_on(sim: &mut Sim, effect: &str) {
    let p = stations(game(sim)).with_effect(effect).next().cloned().unwrap_or_else(|| panic!("no pad '{effect}'"));
    let pid = sim.state.player.expect("player");
    sim.set_position(pid, p.at + Vec3::Y * 0.05);
    idle(sim, 3);
}

/// Swings started in `ticks` with `input` held, next to a sparring dummy in the Drydock's ring.
fn swings_beside_a_sparring_dummy(input: InputFrame, ticks: u32) -> u32 {
    let mut sim = common::sim(SCENE, 1);
    idle(&mut sim, 3);
    stand_on(&mut sim, "ring:fresh");
    stand_on(&mut sim, "ring:spar");
    let dummy = game(&sim).stealth.npcs.iter().find(|(_, n)| n.group == "ring").map(|(&id, _)| id).expect("a ring dummy");
    let feet = sim.feet(dummy).expect("the dummy stands");
    let pid = sim.state.player.expect("player");
    sim.set_position(pid, feet + Vec3::new(1.3, 0.05, 0.0));
    let mut swings = 0;
    let mut was = false;
    for _ in 0..ticks {
        sim.step(&input);
        let now = game(&sim).land.hero.attack.is_some();
        if now && !was {
            swings += 1;
        }
        was = now;
    }
    swings
}

#[test]
fn by_touch_the_basic_attack_swings_by_itself_at_a_foe_in_reach() {
    let touch = InputFrame { held: b::TOUCH, ..Default::default() };
    let n = swings_beside_a_sparring_dummy(touch, 240);
    assert!(n >= 3, "the touch assist swung {n} times in 4 s");
    // The same moments on a pad or keyboard with no button pressed: no swing at all.
    assert_eq!(swings_beside_a_sparring_dummy(InputFrame::default(), 240), 0);
}

#[test]
fn by_touch_the_assist_never_swings_at_a_guard_that_has_not_seen_the_player() {
    // Fresh dummies, not woken by Spar: an assassination or a sneak is the player's choice.
    let mut sim = common::sim(SCENE, 1);
    idle(&mut sim, 3);
    stand_on(&mut sim, "ring:fresh");
    stand_on(&mut sim, "ring:stand_down");
    let dummy = game(&sim).stealth.npcs.iter().find(|(_, n)| n.group == "ring").map(|(&id, _)| id).expect("a ring dummy");
    let feet = sim.feet(dummy).expect("the dummy stands");
    let pid = sim.state.player.expect("player");
    sim.set_position(pid, feet + Vec3::new(1.3, 0.05, 0.0));
    let touch = InputFrame { held: b::TOUCH, ..Default::default() };
    for _ in 0..120 {
        sim.step(&touch);
        assert!(game(&sim).land.hero.attack.is_none(), "swung at an unaware dummy");
    }
}

#[test]
fn by_touch_fire_turns_the_guns_on_the_nearest_enemy_wherever_the_camera_looks() {
    let fired_with = |held: u32| {
        let mut sim = common::sim(SCENE, 1);
        idle(&mut sim, 3);
        // At the helm by the duel buoy: a hostile schooner appears.
        let p = stations(game(&sim)).with_effect("duel:spawn").next().cloned().expect("the duel buoy");
        let g = game_mut(&mut sim);
        g.body = Body::Helm;
        let me = g.sea.mine;
        let s = g.sea.ship_mut(me).expect("the Black Tap");
        s.pos = Vec2::new(p.at.x, p.at.z);
        s.speed = 0.0;
        idle(&mut sim, 3);
        let bearing = game(&sim).sea.nearest_enemy_bearing(400.0).expect("the duel schooner is near");
        // The camera looks the other way.
        game_mut(&mut sim).cam.yaw = bearing + 180.0;
        let fire = InputFrame { held: held | b::FIRE, pressed: b::FIRE, ..Default::default() };
        sim.step(&fire);
        let g = game(&sim);
        let heading = g.sea.my_ship().expect("the Black Tap").heading;
        let enemy_side = pav_kit::naval::weapon_for_bearing(pav_kit::naval::turn_to(heading, bearing));
        (g.sea.weapon, enemy_side)
    };
    let (by_touch, enemy_side) = fired_with(b::TOUCH);
    assert_eq!(by_touch, Some(enemy_side), "touch: the guns on the enemy's side");
    let (by_pad, enemy_side) = fired_with(0);
    assert_ne!(by_pad, Some(enemy_side), "pad: the guns where the camera looks, as ever");
}
