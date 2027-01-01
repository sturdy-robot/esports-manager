// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What each player is like when a career begins.

use std::collections::{BTreeMap, BTreeSet};

use domain::{Effect, Listener, Personality, PlayerId, Trust};

use crate::random::stream;
use crate::{GenreContent, Now, World};

/// How much a background moves the trust that players start with.
const LITTLE: i8 = 10;
/// Someone older than this is a veteran.
const VETERAN: i16 = 25;

/// What every player is like in a new career, and how much they trust the coach.
///
/// A package can say what someone is like. For everyone else it depends only on
/// the seed and their id. A mod that adds another player doesn't change them.
#[must_use]
pub fn first_characters(
    world: &World,
    effects: &BTreeSet<Effect>,
    now: &Now,
    seed: u64,
) -> BTreeMap<PlayerId, Listener> {
    let GenreContent::Moba(content) = &world.genre;
    let players = content.players.iter();
    players
        .map(|(id, player)| {
            let drawn = || Personality::draw(&mut stream(seed, &format!("personality:{id}")));
            let known = world.personalities.get(id).copied();
            let listener = Listener {
                personality: known.unwrap_or_else(drawn),
                trust: first_trust(effects, player.person.age_on(now.today)),
            };
            (id.clone(), listener)
        })
        .collect()
}

fn first_trust(effects: &BTreeSet<Effect>, age: i16) -> Trust {
    let has = |effect| effects.contains(&effect);
    let is_doubted =
        has(Effect::LessTrust) || (has(Effect::LessTrustFromVeterans) && age > VETERAN);
    let more = if has(Effect::MoreTrust) { LITTLE } else { 0 };
    let less = if is_doubted { LITTLE } else { 0 };
    Trust::START.plus(more - less)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Effect, Listener, PlayerId};

    use super::first_characters;
    use crate::save::fake::personality;
    use crate::test_world::{content, player, world};
    use crate::{GenreContent, Now, World};

    fn characters<const COUNT: usize>(
        world: &World,
        effects: [Effect; COUNT],
        seed: u64,
    ) -> BTreeMap<PlayerId, Listener> {
        let now = Now {
            today: "2027-01-04".parse().unwrap(),
            team: "team:strong".parse().unwrap(),
        };
        first_characters(world, &effects.into(), &now, seed)
    }

    // spec: PLYR-015
    #[test]
    fn everyone_is_different_in_each_career() {
        let world = world();
        let first = characters(&world, [], 7);
        assert_eq!(first.len(), 3);
        assert_eq!(characters(&world, [], 7), first);
        let other = characters(&world, [], 8);
        let is_same = |id: &PlayerId| first[id].personality == other[id].personality;
        assert!(!first.keys().any(is_same));
    }

    #[test]
    fn another_player_changes_nobody() {
        let mut world = world();
        let first = characters(&world, [], 7);
        let GenreContent::Moba(content) = &mut world.genre;
        let extra = player("Aba", "2006-03-14", "team:weak", 50);
        content.players.insert("player:aba".parse().unwrap(), extra);
        let second = characters(&world, [], 7);
        assert_eq!(second.len(), 4);
        assert!(first.iter().all(|(id, one)| second[id] == *one));
    }

    // spec: PLYR-016
    #[test]
    fn a_package_can_say_what_someone_is_like() {
        let mut world = world();
        let known = personality([99, 1, 50, 20, 70, 30]);
        let ana: PlayerId = "player:ana".parse().unwrap();
        world.personalities.insert(ana.clone(), known);
        assert_eq!(characters(&world, [], 7)[&ana].personality, known);
    }

    // spec: GAME-026
    #[test]
    fn the_background_changes_how_much_players_trust_the_coach() {
        let trust = |effect| {
            let world = World {
                genre: GenreContent::Moba(content([
                    ("player:a", player("A", "2001-01-04", "team:weak", 50)),
                    ("player:b", player("B", "2001-01-05", "team:weak", 50)),
                ])),
                ..world()
            };
            let all = characters(&world, [effect], 7);
            all.into_values()
                .map(|one| u8::from(one.trust))
                .collect::<Vec<u8>>()
        };
        assert_eq!(trust(Effect::MoreTrust), [60, 60]);
        assert_eq!(trust(Effect::LessTrust), [40, 40]);
        // The first one turned 26 today.
        assert_eq!(trust(Effect::LessTrustFromVeterans), [40, 50]);
        assert_eq!(trust(Effect::GainFans), [50, 50]);
    }
}
