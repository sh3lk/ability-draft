use std::collections::HashSet;

use modlock::prelude::{Connection, Player};

use super::draft::POOL_SIZE;
use super::{pick_board, Draft, Drafter, Entrant, Phase, Rng, Team, ULTIMATE};

fn person(slot: i32, steam_id: u64) -> Connection {
    Connection {
        player: Player::of(slot),
        steam_id,
        name: format!("person {steam_id}"),
        ready: true,
        ..Default::default()
    }
}

fn entrant(connection: &Connection, team: Team) -> Entrant {
    Entrant {
        drafter: Drafter::of(connection),
        slot: Some(connection.player.slot()),
        name: connection.name.clone(),
        team,
    }
}

fn bot(name: &str, team: Team) -> Entrant {
    Entrant {
        drafter: Drafter::Bot,
        slot: None,
        name: name.to_owned(),
        team,
    }
}

/// A draft of two people and four bots, drawn from seed.
fn draft_of(seed: u32) -> Draft {
    let mut rng = Rng::seeded(seed);
    let entrants = vec![
        entrant(&person(1, 11), Team::HiddenKing),
        entrant(&person(2, 22), Team::Archmother),
        bot("Ava", Team::HiddenKing),
        bot("Bo", Team::HiddenKing),
        bot("Cy", Team::Archmother),
        bot("Dex", Team::Archmother),
    ];
    let board = pick_board(&HashSet::new(), &mut rng);
    Draft::new(entrants, board, 0.0, &mut rng)
}

#[test]
fn the_board_holds_distinct_heroes_sorted_by_title() {
    let board = pick_board(&HashSet::new(), &mut Rng::seeded(1));
    assert_eq!(board.len(), POOL_SIZE);
    let names: HashSet<&str> = board.iter().map(|hero| hero.name).collect();
    assert_eq!(names.len(), POOL_SIZE);
    let titles: Vec<String> = board.iter().map(|hero| hero.title.to_lowercase()).collect();
    assert!(titles.is_sorted());
}

#[test]
fn the_board_leaves_out_the_heroes_on_the_map() {
    let all = pick_board(&HashSet::new(), &mut Rng::seeded(2));
    let excluded: HashSet<u32> = all.iter().map(|hero| hero.id).collect();
    let board = pick_board(&excluded, &mut Rng::seeded(2));
    assert!(board.iter().all(|hero| !excluded.contains(&hero.id)));
}

#[test]
fn the_same_seed_draws_the_same_draft() {
    let (one, other) = (draft_of(7), draft_of(7));
    assert_eq!(one.order, other.order);
    let names = |draft: &Draft| -> Vec<String> {
        draft.seats.iter().map(|seat| seat.name.clone()).collect()
    };
    assert_eq!(names(&one), names(&other));
}

#[test]
fn every_seat_has_five_turns_and_the_teams_alternate() {
    let draft = draft_of(3);
    assert_eq!(draft.order.len(), draft.seats.len() * 5);
    for index in 0..draft.seats.len() {
        assert_eq!(draft.order.iter().filter(|turn| **turn == index).count(), 5);
    }
    let round = &draft.order[..draft.seats.len()];
    for pair in round.windows(2) {
        assert_ne!(draft.seats[pair[0]].team, draft.seats[pair[1]].team);
    }
}

#[test]
fn a_draft_left_to_itself_gives_every_seat_a_hero_and_four_abilities() {
    let mut rng = Rng::seeded(5);
    let mut draft = draft_of(5);
    draft.start(0.0);
    let mut now = 0.0;
    while draft.phase == Phase::Picking {
        now += 1.0;
        draft.pick_random(now, &mut rng);
    }
    assert_eq!(draft.phase, Phase::Done);
    let mut heroes = HashSet::new();
    let mut abilities = HashSet::new();
    for seat in &draft.seats {
        assert!(heroes.insert(seat.hero.expect("a hero").name));
        for pick in seat.picks {
            assert!(abilities.insert(pick.expect("an ability").name));
        }
    }
}

#[test]
fn a_pick_out_of_turn_is_refused_and_pings_instead() {
    let mut draft = draft_of(9);
    draft.start(0.0);
    let on_turn = draft.current().expect("a seat on turn");
    let other = (0..draft.seats.len())
        .find(|index| *index != on_turn)
        .expect("another seat");
    let spot = super::Spot {
        hero_index: 0,
        column: 0,
    };
    assert!(!draft.pick(other, spot, 0.0));
    assert!(draft.ping(other, spot));
    assert_eq!(draft.pingers_of(spot, draft.seats[other].team).len(), 1);
    assert!(draft.pick(on_turn, spot, 0.0));
    // A taken spot has no pingers left.
    assert!(draft.pingers_of(spot, draft.seats[other].team).is_empty());
}

#[test]
fn a_seat_follows_its_steam_account_and_not_its_slot() {
    let mut draft = draft_of(4);
    let owner = person(1, 11);
    let index = draft.seat_index_of(&owner).expect("the owner's seat");

    // Another person in the slot the owner left gets nothing of the seat.
    let stranger = person(1, 99);
    draft.follow_slots(&[stranger.clone()]);
    assert_eq!(draft.seat_index_of(&stranger), None);
    assert_eq!(draft.seats[index].slot, None);
    assert!(draft.seats[index].player().is_none());

    // The owner back in another slot has their seat again.
    let back = person(7, 11);
    draft.follow_slots(&[stranger, back.clone()]);
    assert_eq!(draft.seat_index_of(&back), Some(index));
    assert_eq!(draft.seats[index].slot, Some(7));
}

#[test]
fn a_seat_left_is_picked_for_and_comes_back_with_a_full_turn() {
    let mut draft = draft_of(6);
    let index = draft.seat_index_of(&person(1, 11)).expect("a seat");
    draft.leave(index, 0.0);
    assert!(draft.seats[index].away);
    // The other person's ready starts the picks: the one away is not waited for.
    let other = draft.seat_index_of(&person(2, 22)).expect("a seat");
    draft.mark_ready(other, 0.0);
    assert_eq!(draft.phase, Phase::Picking);
    draft.rejoin(index, 0.0);
    assert!(!draft.seats[index].away);
}

#[test]
fn a_person_takes_a_bots_seat_with_what_it_drafted_and_a_full_turn() {
    let mut rng = Rng::seeded(8);
    let mut draft = draft_of(8);
    draft.start(0.0);
    // The picks run until a bot that has drafted something is on turn.
    let mut now = 0.0;
    let index = loop {
        let on_turn = draft.current().expect("a seat on turn");
        let seat = &draft.seats[on_turn];
        if seat.is_bot() && seat.picks.iter().any(Option::is_some) {
            break on_turn;
        }
        now += 1.0;
        draft.pick_random(now, &mut rng);
    };
    let picks = draft.seats[index].picks.map(|pick| pick.map(|pick| pick.name));
    let late = person(5, 55);

    // A person's seat is not taken, nor a seat by one who has one.
    let owned = draft.seat_index_of(&person(1, 11)).expect("a seat");
    assert!(!draft.take_seat(owned, &late, now));
    assert!(!draft.take_seat(index, &person(1, 11), now));

    assert!(draft.take_seat(index, &late, now));
    let seat = &draft.seats[index];
    assert_eq!(draft.seat_index_of(&late), Some(index));
    assert_eq!(seat.slot, Some(5));
    assert_eq!(seat.name, late.name);
    assert_eq!(seat.picks.map(|pick| pick.map(|pick| pick.name)), picks);
    // The bot's short turn became a person's.
    assert!(draft.seconds_left(now) >= 10);

    // The seat is a person's now, so no other takes it.
    assert!(!draft.take_seat(index, &person(6, 66), now));
}

#[test]
fn a_seat_swaps_its_regular_keys_and_never_the_ultimate() {
    let mut draft = draft_of(5);
    let hero = draft.board[0];
    let first = &hero.abilities[0];
    draft.seats[0].picks[0] = Some(first);

    // An empty key is not chosen, nor the ultimate's.
    assert!(!draft.swap(0, 1));
    assert!(!draft.swap(0, ULTIMATE));
    assert_eq!(draft.swapping(0), None);

    // A press chooses a key, and one more on it lets it go.
    assert!(draft.swap(0, 0));
    assert_eq!(draft.swapping(0), Some(0));
    assert!(draft.swap(0, 0));
    assert_eq!(draft.swapping(0), None);

    // A press on another key swaps the two, an empty one too.
    assert!(draft.swap(0, 0));
    assert!(draft.swap(0, 2));
    assert_eq!(draft.swapping(0), None);
    assert!(draft.seats[0].picks[0].is_none());
    assert_eq!(draft.seats[0].picks[2].map(|pick| pick.name), Some(first.name));
}

#[test]
fn a_heros_own_ability_in_its_own_slot_is_native() {
    use super::{native, POOL_HEROES};
    let hero = &POOL_HEROES[0];
    let other = &POOL_HEROES[1];
    assert!(native(hero.id, 1, &hero.abilities[1]));
    assert!(!native(hero.id, 2, &hero.abilities[1]));
    assert!(!native(other.id, 1, &hero.abilities[1]));
    assert!(!native(u32::MAX, 1, &hero.abilities[1]));
}
