use super::{FeederPlan, FeederState};
use crate::views::ingame_hand_common;
use macroquad::prelude as mq;
use nertsio_types as ni_ty;
use nertsio_ui_metrics as metrics;
use rand::Rng;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Debug, strum_macros::EnumIter, strum_macros::Display)]
pub enum PracticeSpec {
    Invert,
    Distribute,
    Stack,
    Flip,
    React,
}

impl PracticeSpec {
    pub fn gen_hand(&self) -> ni_ty::HandState {
        match self {
            PracticeSpec::Invert => ni_ty::HandState::raw(
                vec![ni_ty::HandPlayerState::raw(
                    0,
                    ni_ty::Stack::from_list_unordered({
                        let mut list: Vec<_> = ni_ty::Rank::iter()
                            .map(|rank| {
                                ni_ty::CardInstance::new(
                                    ni_ty::Card::new(ni_ty::Suit::Hearts, rank),
                                    0,
                                )
                            })
                            .collect();
                        list.reverse();
                        list
                    }),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    vec![],
                )],
                vec![lake_stack()],
            ),
            PracticeSpec::Distribute => ni_ty::HandState::raw(
                vec![ni_ty::HandPlayerState::raw(
                    0,
                    ni_ty::Stack::from_list_unordered({
                        let mut next_rank_map: HashMap<_, _> = ni_ty::Suit::iter()
                            .map(|suit| (suit, ni_ty::Rank::KING))
                            .collect();

                        let mut list_src: Vec<_> = ni_ty::Suit::iter()
                            .flat_map(|suit| std::iter::repeat_n(suit, ni_ty::Rank::COUNT.into()))
                            .collect();
                        rand::seq::SliceRandom::shuffle(&mut list_src[..], &mut rand::thread_rng());

                        let mut list = Vec::with_capacity(list_src.len());
                        for suit in list_src {
                            let rank = next_rank_map.get(&suit).unwrap();
                            list.push(ni_ty::CardInstance::new(ni_ty::Card::new(suit, *rank), 0));

                            if let Some(next_rank) = rank.decrement() {
                                next_rank_map.insert(suit, next_rank);
                            } else {
                                next_rank_map.remove(&suit);
                            }
                        }

                        list
                    }),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    vec![],
                )],
                ni_ty::Suit::iter().map(|_| lake_stack()).collect(),
            ),
            PracticeSpec::Stack => ni_ty::HandState::raw(
                vec![ni_ty::HandPlayerState::raw(
                    0,
                    ni_ty::Stack::from_list_unordered({
                        let mut stacks: Vec<_> = ni_ty::Suit::iter()
                            .map(|suit| {
                                vec![ni_ty::CardInstance::new(
                                    ni_ty::Card::new(suit, ni_ty::Rank::KING),
                                    0,
                                )]
                            })
                            .collect();

                        let stacks_count = 5;

                        let mut rng = rand::thread_rng();

                        rand::seq::SliceRandom::shuffle(&mut stacks[..], &mut rng);

                        let mut rank = ni_ty::Rank::KING.decrement().unwrap();

                        loop {
                            let mut next_red: bool = rng.gen();
                            let mut next_black: bool = rng.gen();

                            for stack in &mut stacks {
                                let last = stack.last().unwrap();
                                let new_suit = match last.card.suit.color() {
                                    ni_ty::Color::Red => {
                                        next_black = !next_black;

                                        if next_black {
                                            ni_ty::Suit::Clubs
                                        } else {
                                            ni_ty::Suit::Spades
                                        }
                                    }
                                    ni_ty::Color::Black => {
                                        next_red = !next_red;

                                        if next_red {
                                            ni_ty::Suit::Diamonds
                                        } else {
                                            ni_ty::Suit::Hearts
                                        }
                                    }
                                };

                                stack.push(ni_ty::CardInstance::new(
                                    ni_ty::Card::new(new_suit, rank),
                                    0,
                                ));
                            }

                            match rank.decrement() {
                                Some(value) => {
                                    rank = value;
                                }
                                None => {
                                    break;
                                }
                            }
                        }

                        let mut nerts_cards = Vec::new();

                        while !stacks.is_empty() {
                            let idx = rng.gen_range(0..stacks.len());

                            let current_stacks_count = stacks.len();

                            let stack = stacks.get_mut(idx).unwrap();
                            if current_stacks_count < stacks_count && stack.len() > 1 {
                                let split_idx = rng.gen_range(0..stack.len());

                                let after = stack.split_off(split_idx + 1);

                                nerts_cards.push(stack.pop().unwrap());

                                if stack.is_empty() {
                                    stacks.swap_remove(idx);
                                }

                                if !after.is_empty() {
                                    stacks.push(after);
                                }
                            } else {
                                nerts_cards.push(stack.pop().unwrap());
                                if stack.is_empty() {
                                    stacks.swap_remove(idx);
                                }
                            }
                        }

                        nerts_cards
                    }),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                    (0..5)
                        .map(|_| ni_ty::Stack::new(ni_ty::Ordering::AlternatingDown, false))
                        .collect(),
                )],
                vec![],
            ),
            PracticeSpec::Flip => {
                let mut rng = rand::thread_rng();

                ni_ty::HandState::raw(
                    vec![
                        ni_ty::HandPlayerState::raw(
                            0,
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            ni_ty::Stack::from_list_unordered({
                                let mut result: Vec<_> = ni_ty::gen_player_deck(0)
                                    .filter(|x| x.card.rank != ni_ty::Rank::ACE)
                                    .collect();

                                let count = 32;

                                rand::seq::SliceRandom::partial_shuffle(
                                    &mut result[..],
                                    &mut rng,
                                    count,
                                );
                                result.truncate(count);

                                result
                            }),
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            vec![],
                        ),
                        ni_ty::HandPlayerState::raw(
                            1,
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            ni_ty::Stack::from_list_unordered({
                                let mut result: Vec<_> = ni_ty::Suit::iter()
                                    .chain(ni_ty::Suit::iter())
                                    .map(|suit| {
                                        ni_ty::CardInstance::new(
                                            ni_ty::Card::new(suit, ni_ty::Rank::ACE),
                                            1,
                                        )
                                    })
                                    .collect();
                                rand::seq::SliceRandom::shuffle(&mut result[..], &mut rng);
                                result
                            }),
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            vec![],
                        ),
                    ],
                    (0..(2 * 4)).map(|_| lake_stack()).collect(),
                )
            }
            PracticeSpec::React => {
                let mut rng = rand::thread_rng();

                let (tableau_stacks, feeder_stack) = {
                    let mut tableau_stacks = vec![
                        ni_ty::Stack::new(ni_ty::Ordering::AlternatingDown, false),
                        ni_ty::Stack::new(ni_ty::Ordering::AlternatingDown, false),
                        ni_ty::Stack::new(ni_ty::Ordering::AlternatingDown, false),
                        ni_ty::Stack::new(ni_ty::Ordering::AlternatingDown, false),
                    ];
                    let mut feeder_stack =
                        ni_ty::Stack::from_list_unordered(ni_ty::gen_player_deck(1).collect());

                    let mut rank = ni_ty::Rank::KING;
                    loop {
                        for mut pair in [
                            [ni_ty::Suit::Spades, ni_ty::Suit::Clubs],
                            [ni_ty::Suit::Diamonds, ni_ty::Suit::Hearts],
                        ] {
                            rand::seq::SliceRandom::shuffle(&mut pair[..], &mut rng);

                            let card1 =
                                ni_ty::CardInstance::new(ni_ty::Card::new(pair[0], rank), 0);
                            for stack in &mut tableau_stacks {
                                if stack.try_add(card1).is_ok() {
                                    break;
                                }
                            }

                            feeder_stack
                                .try_add(ni_ty::CardInstance::new(
                                    ni_ty::Card::new(pair[1], rank),
                                    1,
                                ))
                                .unwrap();
                        }

                        match rank.decrement() {
                            Some(new_rank) => rank = new_rank,
                            None => break,
                        }
                    }

                    feeder_stack.shuffle(&mut rng);

                    (tableau_stacks, feeder_stack)
                };

                ni_ty::HandState::raw(
                    vec![
                        ni_ty::HandPlayerState::raw(
                            0,
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            tableau_stacks,
                        ),
                        ni_ty::HandPlayerState::raw(
                            0,
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            feeder_stack,
                            ni_ty::Stack::new(ni_ty::Ordering::Any, false),
                            vec![],
                        ),
                    ],
                    (0..(2 * 4)).map(|_| lake_stack()).collect(),
                )
            }
        }
    }

    pub fn is_done(&self, hand: &ni_ty::HandState) -> bool {
        match self {
            PracticeSpec::Invert | PracticeSpec::Distribute | PracticeSpec::Stack => {
                hand.players()[0].nerts_stack().is_empty()
            }
            PracticeSpec::Flip => {
                let player = &hand.players()[0];

                player.stock_stack().is_empty() && player.waste_stack().is_empty()
            }
            PracticeSpec::React => hand.players()[0]
                .tableau_stacks()
                .iter()
                .all(|x| x.is_empty()),
        }
    }

    pub fn metrics(&self, hand: &ni_ty::HandState) -> metrics::HandMetrics {
        ingame_hand_common::hand_metrics(
            hand,
            match self {
                PracticeSpec::Invert => ni_ty::Rank::COUNT.into(),
                PracticeSpec::Distribute | PracticeSpec::Stack => {
                    usize::from(ni_ty::Rank::COUNT) * 4
                }
                PracticeSpec::Flip | PracticeSpec::React => 0,
            },
        )
    }

    pub fn update_feeder(
        &self,
        feeder_state: &mut FeederState,
        hand: &mut ni_ty::HandState,
        started: bool,
    ) {
        let metrics = self.metrics(hand);

        match self {
            PracticeSpec::Flip => {
                let stock_pos = metrics.stack_pos(ni_ty::StackLocation::Player(
                    1,
                    ni_ty::PlayerStackLocation::Stock,
                ));

                if feeder_state.plan.is_none() {
                    if !(mq::Rect {
                        x: stock_pos.0,
                        y: stock_pos.1,
                        w: metrics::CARD_WIDTH,
                        h: metrics::CARD_HEIGHT,
                    })
                    .contains(feeder_state.mouse.position.into())
                    {
                        log::debug!("setting plan to summon");
                        feeder_state.plan = Some(FeederPlan::Summon);
                    } else if started {
                        let my_player = &hand.players()[0];

                        let my_available_cards: HashSet<_> = (
                            // cards on the next pass
                            my_player
                                .waste_stack()
                                .cards()
                                .iter()
                                .chain(my_player.stock_stack().cards().iter().rev())
                                .skip(2)
                                .step_by(3)
                        )
                        .chain(
                            // remaining cards on this pass
                            my_player
                                .stock_stack()
                                .cards()
                                .iter()
                                .rev()
                                .skip(2)
                                .step_by(3),
                        )
                        .chain(
                            // currently available waste card
                            my_player.waste_stack().last(),
                        )
                        .chain(
                            // last card in stock
                            my_player.stock_stack().first(),
                        )
                        .map(|x| x.card)
                        .collect();

                        let mut playable_count = my_available_cards
                            .iter()
                            .filter(|x| x.rank == ni_ty::Rank::ACE)
                            .count();
                        for stack in hand.lake_stacks() {
                            if let Some(last) = stack.last() {
                                if let Some(next) = last.card.rank.increment() {
                                    if my_available_cards
                                        .contains(&ni_ty::Card::new(last.card.suit, next))
                                    {
                                        playable_count += 1;
                                    }
                                }
                            }
                        }

                        log::debug!(
                            "feeder: {}/{} playable",
                            playable_count,
                            my_available_cards.len()
                        );

                        if playable_count < my_available_cards.len() / 3 || playable_count < 2 {
                            // not enough playable, feed one

                            let mut aces = hand.players()[1]
                                .stock_stack()
                                .cards()
                                .iter()
                                .filter(|x| x.card.rank == ni_ty::Rank::ACE);

                            let current_tops: HashSet<_> = hand
                                .lake_stacks()
                                .iter()
                                .filter_map(|x| x.last().map(|x| x.card))
                                .collect();

                            let has_empty = hand.lake_stacks().iter().any(|x| x.is_empty());

                            {
                                let mut state: Vec<_> = hand
                                    .lake_stacks()
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(idx, x)| match x.last() {
                                        Some(x) => x.card.rank.increment().and_then(|rank| {
                                            rank.increment().map(|following_rank| {
                                                (
                                                    idx,
                                                    ni_ty::Card::new(x.card.suit, rank),
                                                    ni_ty::Card::new(x.card.suit, following_rank),
                                                )
                                            })
                                        }),
                                        None => aces.next().map(|card| {
                                            (
                                                idx,
                                                card.card,
                                                ni_ty::Card::new(
                                                    card.card.suit,
                                                    card.card.rank.increment().unwrap(),
                                                ),
                                            )
                                        }),
                                    })
                                    .filter(|(_, card, _)| !my_available_cards.contains(card))
                                    .collect();

                                let feeder_player = hand.players_mut().get_mut(1).unwrap();

                                'outer: while !state.is_empty() {
                                    log::debug!("new state: {:?}", state);

                                    for (target_idx, play_card, target_card) in &state {
                                        if my_available_cards.contains(target_card) {
                                            // remove used aces
                                            let stock_stack = feeder_player.stock_stack_mut();
                                            if let Some(idx) = stock_stack
                                                .cards()
                                                .iter()
                                                .position(|x| x.card == *play_card)
                                            {
                                                stock_stack.cards_mut().swap_remove(idx);
                                            }

                                            feeder_player
                                                .waste_stack_mut()
                                                .try_add(ni_ty::CardInstance::new(*play_card, 1))
                                                .unwrap();

                                            log::debug!(
                                                "summoned a card {:?} {:?}",
                                                play_card,
                                                target_card
                                            );

                                            feeder_state.plan = Some(FeederPlan::HandAction(
                                                ni_ty::HandAction::Move {
                                                    from: ni_ty::StackLocation::Player(
                                                        1,
                                                        ni_ty::PlayerStackLocation::Waste,
                                                    ),
                                                    count: 1,
                                                    to: ni_ty::StackLocation::Lake(
                                                        *target_idx as u16,
                                                    ),
                                                },
                                            ));

                                            break 'outer;
                                        }
                                    }

                                    state = state
                                        .into_iter()
                                        .filter_map(|(idx, play_card, target_card)| {
                                            // don't try to bring up a duplicate stack
                                            if match target_card.rank.decrement() {
                                                Some(next_rank) => current_tops.contains(
                                                    &ni_ty::Card::new(target_card.suit, next_rank),
                                                ),
                                                None => false,
                                            } {
                                                None
                                            } else {
                                                target_card.rank.increment().map(|rank| {
                                                    (
                                                        idx,
                                                        play_card,
                                                        ni_ty::Card {
                                                            suit: target_card.suit,
                                                            rank,
                                                        },
                                                    )
                                                })
                                            }
                                        })
                                        .collect();
                                }
                            }

                            if feeder_state.plan.is_none() {
                                // No plan to add cards, maybe remove some

                                let mut state: Vec<_> = hand
                                    .lake_stacks()
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(idx, stack)| {
                                        stack.last().map(|card| (idx, 1, card.card))
                                    })
                                    .collect();

                                'outer: while !state.is_empty() {
                                    for (target_idx, take_count, target_card) in &state {
                                        if my_available_cards.contains(target_card) {
                                            // Removing these would allow the player to play a card

                                            // Make sure the current state isn't *also* needed for
                                            // an available card
                                            if let Some(next_rank) = target_card.rank.increment() {
                                                if my_available_cards.contains(&ni_ty::Card::new(
                                                    target_card.suit,
                                                    next_rank,
                                                )) {
                                                    continue;
                                                }
                                            }

                                            // Make sure the resulting stack isn't a duplicate
                                            if match target_card.rank.decrement() {
                                                Some(prev_rank) => current_tops.contains(
                                                    &ni_ty::Card::new(target_card.suit, prev_rank),
                                                ),
                                                None => has_empty,
                                            } {
                                                continue;
                                            }

                                            feeder_state.plan = Some(FeederPlan::Retract {
                                                from: ni_ty::StackLocation::Lake(
                                                    *target_idx as u16,
                                                ),
                                                count: *take_count,
                                            });

                                            break 'outer;
                                        }
                                    }

                                    state = state
                                        .into_iter()
                                        .filter_map(|(target_idx, take_count, target_card)| {
                                            target_card.rank.decrement().map(|rank| {
                                                (
                                                    target_idx,
                                                    take_count + 1,
                                                    ni_ty::Card::new(target_card.suit, rank),
                                                )
                                            })
                                        })
                                        .collect();
                                }
                            }

                            match feeder_state.plan {
                                Some(plan) => {
                                    log::debug!("Got a plan: {:?}", plan);
                                }
                                None => {
                                    log::debug!("still no plan");
                                }
                            }
                        }
                    }
                }
            }
            PracticeSpec::React => {
                if feeder_state.plan.is_none() {
                    let stock_pos = metrics.stack_pos(ni_ty::StackLocation::Player(
                        1,
                        ni_ty::PlayerStackLocation::Stock,
                    ));

                    if !(mq::Rect {
                        x: stock_pos.0,
                        y: stock_pos.1,
                        w: metrics::CARD_WIDTH,
                        h: metrics::CARD_HEIGHT,
                    })
                    .contains(feeder_state.mouse.position.into())
                    {
                        log::debug!("setting plan to summon");
                        feeder_state.plan = Some(FeederPlan::Summon);
                    } else if started {
                        let feeder_player = hand.players().get(1).unwrap();

                        let mut plan = None;
                        for idx in 0..feeder_player.stock_stack().len() {
                            let card: ni_ty::CardInstance =
                                feeder_player.stock_stack().cards()[idx];

                            let mut lake_stack_indices: Vec<_> =
                                (0..hand.lake_stacks().len()).collect();
                            rand::seq::SliceRandom::shuffle(
                                &mut lake_stack_indices[..],
                                &mut rand::thread_rng(),
                            );

                            for target_idx in lake_stack_indices {
                                let stack = &hand.lake_stacks()[target_idx];
                                if stack.can_add(card) {
                                    plan = Some((idx, target_idx));
                                    break;
                                }
                            }
                        }

                        if let Some((idx, target_idx)) = plan {
                            let feeder_player = hand.players_mut().get_mut(1).unwrap();

                            let card = feeder_player.stock_stack_mut().cards_mut().swap_remove(idx);

                            // A previous failed feed could leave extra cards in waste
                            feeder_player.return_stock();

                            feeder_player.waste_stack_mut().try_add(card).unwrap();

                            feeder_state.plan =
                                Some(FeederPlan::HandAction(ni_ty::HandAction::Move {
                                    from: ni_ty::StackLocation::Player(
                                        1,
                                        ni_ty::PlayerStackLocation::Waste,
                                    ),
                                    count: 1,
                                    to: ni_ty::StackLocation::Lake(target_idx as u16),
                                }));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn lake_stack() -> ni_ty::Stack {
    ni_ty::Stack::new(ni_ty::Ordering::SingleSuitUp, true)
}
