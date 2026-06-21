#[derive(Debug)]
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
}

#[derive(Debug)]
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

#[derive(Debug)]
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

#[derive(Debug)]
struct DiscardPile {
    asc: bool,
    card: u8,
}

#[derive(Debug)]
struct Hand(Vec<u8>);

// TODO: more than one player
#[derive(Debug)]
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
    let game = Game::new_random(Rules::default(), &mut rng);
    dbg!(game);
}
