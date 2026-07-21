use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Hearts,
    Diamonds,
    Clubs,
    Spades,
}

impl Suit {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'h' | 'H' | '♥' => Some(Suit::Hearts),
            'd' | 'D' | '♦' => Some(Suit::Diamonds),
            'c' | 'C' | '♣' => Some(Suit::Clubs),
            's' | 'S' | '♠' => Some(Suit::Spades),
            _ => None,
        }
    }
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Suit::Hearts => write!(f, "♥"),
            Suit::Diamonds => write!(f, "♦"),
            Suit::Clubs => write!(f, "♣"),
            Suit::Spades => write!(f, "♠"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Rank {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '2' => Some(Rank::Two),
            '3' => Some(Rank::Three),
            '4' => Some(Rank::Four),
            '5' => Some(Rank::Five),
            '6' => Some(Rank::Six),
            '7' => Some(Rank::Seven),
            '8' => Some(Rank::Eight),
            '9' => Some(Rank::Nine),
            't' | 'T' | '1' => Some(Rank::Ten),
            'j' | 'J' => Some(Rank::Jack),
            'q' | 'Q' => Some(Rank::Queen),
            'k' | 'K' => Some(Rank::King),
            'a' | 'A' => Some(Rank::Ace),
            _ => None,
        }
    }

    pub fn value(&self) -> u8 {
        match self {
            Rank::Two => 2,
            Rank::Three => 3,
            Rank::Four => 4,
            Rank::Five => 5,
            Rank::Six => 6,
            Rank::Seven => 7,
            Rank::Eight => 8,
            Rank::Nine => 9,
            Rank::Ten => 10,
            Rank::Jack => 11,
            Rank::Queen => 12,
            Rank::King => 13,
            Rank::Ace => 14,
        }
    }

    pub fn from_value(v: u8) -> Option<Self> {
        match v {
            2 => Some(Rank::Two),
            3 => Some(Rank::Three),
            4 => Some(Rank::Four),
            5 => Some(Rank::Five),
            6 => Some(Rank::Six),
            7 => Some(Rank::Seven),
            8 => Some(Rank::Eight),
            9 => Some(Rank::Nine),
            10 => Some(Rank::Ten),
            11 => Some(Rank::Jack),
            12 => Some(Rank::Queen),
            13 => Some(Rank::King),
            14 => Some(Rank::Ace),
            _ => None,
        }
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rank::Two => write!(f, "2"),
            Rank::Three => write!(f, "3"),
            Rank::Four => write!(f, "4"),
            Rank::Five => write!(f, "5"),
            Rank::Six => write!(f, "6"),
            Rank::Seven => write!(f, "7"),
            Rank::Eight => write!(f, "8"),
            Rank::Nine => write!(f, "9"),
            Rank::Ten => write!(f, "T"),
            Rank::Jack => write!(f, "J"),
            Rank::Queen => write!(f, "Q"),
            Rank::King => write!(f, "K"),
            Rank::Ace => write!(f, "A"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Self {
        Card { rank, suit }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.len() < 2 || s.len() > 3 {
            return None;
        }

        let chars: Vec<char> = s.chars().collect();
        let (rank_char, suit_char) = if s.len() == 3 {
            // e.g. "10h" -> rank='1', suit='0' is wrong
            // Actually "10h" -> rank_char='1', next='0', suit='h'
            // We need to parse "10" as Ten
            if chars[0] == '1' && chars[1] == '0' {
                ('T', chars[2])
            } else {
                return None;
            }
        } else {
            (chars[0], chars[1])
        };

        let rank = Rank::from_char(rank_char)?;
        let suit = Suit::from_char(suit_char)?;
        Some(Card::new(rank, suit))
    }

    /// Parse a shorthand like "Ah", "Td", "Ks", "2c"
    pub fn parse(s: &str) -> Option<Self> {
        Self::from_str(s)
    }

    pub fn is_red(&self) -> bool {
        self.suit == Suit::Hearts || self.suit == Suit::Diamonds
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank, self.suit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HandRank {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
    RoyalFlush,
}

impl HandRank {
    pub fn value(&self) -> u8 {
        match self {
            HandRank::HighCard => 0,
            HandRank::OnePair => 1,
            HandRank::TwoPair => 2,
            HandRank::ThreeOfAKind => 3,
            HandRank::Straight => 4,
            HandRank::Flush => 5,
            HandRank::FullHouse => 6,
            HandRank::FourOfAKind => 7,
            HandRank::StraightFlush => 8,
            HandRank::RoyalFlush => 9,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            HandRank::HighCard => "High Card",
            HandRank::OnePair => "One Pair",
            HandRank::TwoPair => "Two Pair",
            HandRank::ThreeOfAKind => "Three of a Kind",
            HandRank::Straight => "Straight",
            HandRank::Flush => "Flush",
            HandRank::FullHouse => "Full House",
            HandRank::FourOfAKind => "Four of a Kind",
            HandRank::StraightFlush => "Straight Flush",
            HandRank::RoyalFlush => "Royal Flush",
        }
    }
}

impl fmt::Display for HandRank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Parse multiple cards from a space-separated or comma-separated string.
/// Example: "Ah Kd Qs" or "Ah,Kd,Qs" or "Ah Kd Qs Jc Td"
pub fn parse_cards(input: &str) -> Vec<Card> {
    let separators = [',', ' ', '\t', '|'];
    let tokens: Vec<&str> = input
        .split(|c: char| separators.contains(&c))
        .filter(|s| !s.is_empty())
        .collect();

    tokens.iter().filter_map(|t| Card::parse(t)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rank_from_char() {
        assert_eq!(Rank::from_char('2'), Some(Rank::Two));
        assert_eq!(Rank::from_char('A'), Some(Rank::Ace));
        assert_eq!(Rank::from_char('a'), Some(Rank::Ace));
        assert_eq!(Rank::from_char('T'), Some(Rank::Ten));
        assert_eq!(Rank::from_char('t'), Some(Rank::Ten));
        assert_eq!(Rank::from_char('X'), None);
    }

    #[test]
    fn test_rank_ordering() {
        assert!(Rank::Two < Rank::Ace);
        assert!(Rank::King < Rank::Ace);
        assert!(Rank::Ten > Rank::Nine);
    }

    #[test]
    fn test_suit_from_char() {
        assert_eq!(Suit::from_char('h'), Some(Suit::Hearts));
        assert_eq!(Suit::from_char('H'), Some(Suit::Hearts));
        assert_eq!(Suit::from_char('♥'), Some(Suit::Hearts));
        assert_eq!(Suit::from_char('d'), Some(Suit::Diamonds));
        assert_eq!(Suit::from_char('s'), Some(Suit::Spades));
        assert_eq!(Suit::from_char('c'), Some(Suit::Clubs));
        assert_eq!(Suit::from_char('x'), None);
    }

    #[test]
    fn test_card_parse() {
        let card = Card::parse("Ah").unwrap();
        assert_eq!(card.rank, Rank::Ace);
        assert_eq!(card.suit, Suit::Hearts);

        let card = Card::parse("Td").unwrap();
        assert_eq!(card.rank, Rank::Ten);
        assert_eq!(card.suit, Suit::Diamonds);

        let card = Card::parse("2c").unwrap();
        assert_eq!(card.rank, Rank::Two);
        assert_eq!(card.suit, Suit::Clubs);

        let card = Card::parse("Ks").unwrap();
        assert_eq!(card.rank, Rank::King);
        assert_eq!(card.suit, Suit::Spades);

        // 10h format
        let card = Card::parse("10h").unwrap();
        assert_eq!(card.rank, Rank::Ten);
        assert_eq!(card.suit, Suit::Hearts);
    }

    #[test]
    fn test_card_display() {
        assert_eq!(Card::new(Rank::Ace, Suit::Hearts).to_string(), "A♥");
        assert_eq!(Card::new(Rank::Ten, Suit::Diamonds).to_string(), "T♦");
    }

    #[test]
    fn test_parse_cards() {
        let cards = parse_cards("Ah Kd Qs Jc Td");
        assert_eq!(cards.len(), 5);
        assert_eq!(cards[0].rank, Rank::Ace);
        assert_eq!(cards[1].rank, Rank::King);
        assert_eq!(cards[2].rank, Rank::Queen);
        assert_eq!(cards[3].rank, Rank::Jack);
        assert_eq!(cards[4].rank, Rank::Ten);
    }

    #[test]
    fn test_parse_cards_comma_separated() {
        let cards = parse_cards("Ah,Kd,Qs");
        assert_eq!(cards.len(), 3);
    }

    #[test]
    fn test_hand_rank_ordering() {
        assert!(HandRank::HighCard < HandRank::RoyalFlush);
        assert!(HandRank::Flush > HandRank::Straight);
        assert!(HandRank::RoyalFlush == HandRank::RoyalFlush);
    }

    #[test]
    fn test_hand_rank_names() {
        assert_eq!(HandRank::RoyalFlush.name(), "Royal Flush");
        assert_eq!(HandRank::FullHouse.name(), "Full House");
        assert_eq!(HandRank::OnePair.name(), "One Pair");
    }

    #[test]
    fn test_card_is_red() {
        assert!(Card::new(Rank::Ace, Suit::Hearts).is_red());
        assert!(Card::new(Rank::King, Suit::Diamonds).is_red());
        assert!(!Card::new(Rank::Ace, Suit::Spades).is_red());
        assert!(!Card::new(Rank::King, Suit::Clubs).is_red());
    }

    #[test]
    fn test_card_invalid() {
        assert!(Card::parse("").is_none());
        assert!(Card::parse("X").is_none());
        assert!(Card::parse("1").is_none());
        assert!(Card::parse("AhX").is_none());
    }
}
