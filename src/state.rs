use std::i16;

use crate::io::Input;

static DEPARTURE_LIMIT: usize = 15;
static TEMPORARY_LIMIT: usize = 20;
static LINE_NUMBER: usize = 10;
static TRAIN_NUMBER: usize = 100;

pub struct State {
    departure: Vec<Vec<u8>>,
    temporary: Vec<Vec<u8>>,
    is_next_train: [bool; TRAIN_NUMBER], //　各列車について次の番号の列車と隣接しているかどうか
    is_top_place: [bool; LINE_NUMBER],   //各列の先頭が正しい車両かどうか
}

impl State {
    pub fn new() -> Self {
        let input = Input::new();
        let departure = input.departure;
        let mut is_next_train = [false; TRAIN_NUMBER];
        let mut is_top_place = [false; LINE_NUMBER];
        let temporary = vec![vec![]; LINE_NUMBER];
        for (i, line) in departure.iter().enumerate() {
            if line[0] == (i * 10) as u8 {
                is_top_place[i] = true;
            }
            for j in 0..9 {
                if line[j] + 1 == line[j + 1] && line[j] % 10 != 9 {
                    is_next_train[line[j] as usize] = true;
                }
            }
        }
        Self {
            departure,
            temporary,
            is_next_train,
            is_top_place,
        }
    }
    fn evaluate(&self) -> i16 {
        let mut score = 0;
        score += self.is_next_train.iter().filter(|&&x| x).count() as i16;
        score += self.is_top_place.iter().filter(|&&x| x).count() as i16;
        score
    }
    fn select_next_turn_action(self) {
        let mut dp = [[Node::new(); LINE_NUMBER + 1]; LINE_NUMBER + 1];
        dp[0][0].score = self.evaluate();
        for i in 0..10usize {
            for j in 0..10usize {
                if i < LINE_NUMBER {
                    relax(&mut dp, (i, j), (i + 1, j), 0, None);
                }
                if j < LINE_NUMBER {
                    relax(&mut dp, (i, j), (i, j + 1), 0, None);
                }

                for k in 1..=self.departure[i].len() {
                    let action = Action::ToTemporary(i, j, k);
                    let diff = match self.eval_action(action) {
                        Ok(rec) => rec,
                        Err(()) => continue,
                    };
                    relax(&mut dp, (i, j), (i + 1, j + 1), diff, Some(action));
                }
                for k in 1..=self.temporary[j].len() {
                    let action = Action::ToDeparture(j, i, k);
                    let diff = match self.eval_action(action) {
                        Ok(rec) => rec,
                        Err(()) => continue,
                    };
                    relax(&mut dp, (i, j), (i + 1, j + 1), diff, Some(action));
                }
            }
        }
    }
    // action一回でのスコアの差分を返す関数
    fn eval_action(&self, action: Action) -> Result<i16, ()> {
        let mut diff = 0;
        match action {
            Action::ToTemporary(from, to, len) => {
                let dep_len = self.departure[from].len();
                if dep_len < len || self.temporary[to].len() + len > TEMPORARY_LIMIT {
                    Err(())
                } else {
                    if let (Some(&a), Some(&b)) =
                        (self.departure[from].last(), self.temporary[to].first())
                    {
                        if a + 1 == b && a % 10 != 9 {
                            diff += 1;
                        }
                    }
                    if dep_len > len {
                        let a = self.departure[from][dep_len - len - 1];
                        let b = self.departure[from][dep_len - len];
                        if a + 1 == b && a % 10 != 9 {
                            diff -= 1;
                        }
                    } else if self.is_top_place[from] {
                        diff -= 1;
                    }
                    Ok(diff)
                }
            }
            Action::ToDeparture(from, to, len) => {
                let tmp_len = self.temporary[from].len();
                if tmp_len < len || self.departure[to].len() + len > DEPARTURE_LIMIT {
                    Err(())
                } else {
                    if let (Some(&a), Some(&b)) =
                        (self.departure[to].last(), self.temporary[from].first())
                    {
                        if a + 1 == b && a % 10 != 9 {
                            diff += 1;
                        }
                    }
                    if tmp_len > len {
                        let a = self.temporary[from][len - 1];
                        let b = self.temporary[from][len];
                        if a + 1 == b && a % 10 != 9 {
                            diff -= 1;
                        }
                    }
                    if self.departure[to].is_empty() && self.temporary[from][0] == (to * 10) as u8 {
                        diff += 1;
                    }
                    Ok(diff)
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Prev {
    pi: usize,
    pj: usize,
    action: Option<Action>,
}

#[derive(Clone, Copy)]
struct Node {
    score: i16,
    prev: Option<Prev>,
}

impl Node {
    fn new() -> Self {
        Self {
            score: i16::MIN,
            prev: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Action {
    ToDeparture(usize, usize, usize),
    ToTemporary(usize, usize, usize),
}
fn relax(
    dp: &mut [[Node; LINE_NUMBER + 1]; LINE_NUMBER + 1],
    from: (usize, usize),
    to: (usize, usize),
    diff: i16,
    action: Option<Action>,
) {
    let (ni, nj) = to;
    let new_score = dp[from.0][from.1].score + diff;

    if new_score > dp[ni][nj].score {
        dp[ni][nj].score = new_score;
        dp[ni][nj].prev = Some(Prev {
            pi: from.0,
            pj: from.1,
            action,
        });
    }
}
