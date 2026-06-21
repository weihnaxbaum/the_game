/// Terminology used:
/// - move: playing a single card
/// - turn: playing n cards and then drawing cards
#[derive(Debug, Clone)]
struct Game {
    deck: Deck,
    discard_piles: DiscardPiles,
    hand: Hand,
    rules: Rules,
}

impl Game {
    fn new_random(rules: Rules, rng: &mut Rng) -> Self {
        let mut deck = Deck::new_random(rng);
        let hand = Hand(
            deck.0
                .split_off(deck.0.len() - rules.cards_on_hand as usize),
        );
        Self {
            deck,
            discard_piles: DiscardPiles::default(),
            hand,
            rules,
        }
    }

    fn cards_left(&self) -> u8 {
        self.deck.0.len() as u8 + self.hand.0.len() as u8
    }

    fn random_minimal_turn(&mut self, rng: &mut Rng) -> Result<(), ()> {
        if self.hand.0.is_empty() {
            self.random_move(rng)?;
        } else {
            let before = self.clone();
            for _ in 0..self.rules.min_cards_per_turn {
                if self.random_move(rng).is_err() {
                    *self = before;
                    return Err(());
                }
            }
        }
        self.draw_cards();
        Ok(())
    }

    fn random_move(&mut self, rng: &mut Rng) -> Result<(), ()> {
        let moves = self.possible_moves();
        assert!(moves.len() <= u8::MAX as usize + 1);
        if moves.is_empty() {
            return Err(());
        }
        let i = rng.u8() as usize % moves.len(); // TODO: uniform distribution
        moves[i].apply(self);
        Ok(())
    }

    fn draw_cards(&mut self) {
        self.hand.0.extend(
            self.deck.0.split_off(
                self.deck.0.len() + self.hand.0.len() - self.rules.cards_on_hand as usize,
            ),
        );
    }

    fn possible_moves(&self) -> Vec<Move> {
        self.hand
            .0
            .iter()
            .flat_map(|card| {
                self.discard_piles
                    .0
                    .iter()
                    .enumerate()
                    .filter_map(|pile| Move::new(*card, pile))
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
struct Deck(Vec<u8>);

impl Deck {
    fn new_random(rng: &mut Rng) -> Self {
        let mut vec: Vec<_> = (2..=99).collect();
        for _ in 0..500 {
            let i1 = rng.u8() as usize % vec.len();
            let i2 = rng.u8() as usize % vec.len();
            vec.swap(i1, i2);
        }
        Self(vec)
    }
}

#[derive(Debug, Clone)]
struct DiscardPiles([DiscardPile; 4]);

impl Default for DiscardPiles {
    fn default() -> Self {
        Self([
            DiscardPile { asc: true, card: 1 },
            DiscardPile { asc: true, card: 1 },
            DiscardPile {
                asc: false,
                card: 100,
            },
            DiscardPile {
                asc: false,
                card: 100,
            },
        ])
    }
}

#[derive(Debug, Clone, Copy)]
struct DiscardPile {
    asc: bool,
    card: u8,
}

#[derive(Debug, Clone)]
struct Hand(Vec<u8>);

#[derive(Debug, Clone, Copy)]
struct Move {
    card: u8,
    pile: u8,
}

impl Move {
    fn new(card: u8, pile: (usize, &DiscardPile)) -> Option<Self> {
        let mov = Self {
            card,
            pile: pile.0 as u8,
        };
        if pile.1.asc && card > pile.1.card
            || !pile.1.asc && card < pile.1.card
            || pile.1.card.abs_diff(card) == 10
        {
            Some(mov)
        } else {
            None
        }
    }

    fn apply(&self, game: &mut Game) {
        game.hand.0.retain(|card| *card != self.card);
        game.discard_piles.0[self.pile as usize].card = self.card;
    }
}

// TODO: more than one player
#[derive(Debug, Clone, Copy)]
struct Rules {
    cards_on_hand: u8,
    min_cards_per_turn: u8,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            cards_on_hand: 8,
            min_cards_per_turn: 2,
        }
    }
}

#[derive(Debug)]
struct Rng(u8);

impl Rng {
    fn u8(&mut self) -> u8 {
        self.0 ^= self.0 << 7;
        self.0 ^= self.0 >> 5;
        self.0 ^= self.0 << 3;
        self.0
    }
}

fn main() {
    let mut rng = Rng(1);
    let mut game = Game::new_random(Rules::default(), &mut rng);
    dbg!(&game);
    while game.random_minimal_turn(&mut rng).is_ok() {
        dbg!(&game);
    }
    dbg!(game.cards_left());
}
