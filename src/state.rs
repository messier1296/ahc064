use crate::io::Input;

static DEPARTURE_LIMIT: usize = 15;
static TEMPORARY_LIMIT: usize = 20;
static LINE_NUMBER: usize = 10;
static TRAIN_NUMBER: usize = 100;
static NEXT_BOUNOUS: i32 = 2; // 次の番号の列車と隣接したら加点
static PLACE_BOUNOUS: i32 = 1; // 次の番号の列車に一手かけると隣接できるときに加点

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
    fn evaluate(&self) -> i32 {
        let mut score = 0;
        score += self.is_next_train.iter().filter(|&&x| x).count() as i32 * NEXT_BOUNOUS;
        score += self.is_top_place.iter().filter(|&&x| x).count() as i32 * NEXT_BOUNOUS;
        for d in self.departure.iter() {
            for t in self.temporary.iter() {
                if d[0] + 1 == t[0] || d[0] == t[0] + 1 {
                    score += PLACE_BOUNOUS;
                }
            }
        }
        score
    }
    fn select_next_turn_action(&self) -> Option<Vec<Action>> {
        // dp[i][j] 移動元をi列目までから,移動先をj列目までから選んだときの最も効率のいい移動
        let mut dp = [[Node::new(); LINE_NUMBER + 1]; LINE_NUMBER + 1];
        dp[0][0].score = self.evaluate();
        for i in 0..10usize {
            for j in 0..10usize {
                if i < LINE_NUMBER {
                    relax(&mut dp, (i, j), (i + 1, j), 0, None, self);
                }
                if j < LINE_NUMBER {
                    relax(&mut dp, (i, j), (i, j + 1), 0, None, self);
                }

                for k in 1..=self.departure[i].len() {
                    let action = Action::ToTemporary(i, j, k);
                    let diff = match self.eval_action(action, dp[i][j]) {
                        Ok(rec) => rec,
                        Err(()) => continue,
                    };
                    relax(&mut dp, (i, j), (i + 1, j + 1), diff, Some(action), self);
                }
                for k in 1..=self.temporary[j].len() {
                    let action = Action::ToDeparture(j, i, k);
                    let diff = match self.eval_action(action, dp[i][j]) {
                        Ok(rec) => rec,
                        Err(()) => continue,
                    };
                    relax(&mut dp, (i, j), (i + 1, j + 1), diff, Some(action), self);
                }
            }
        }
        let mut ans = vec![];
        let mut pi = LINE_NUMBER;
        let mut pj = LINE_NUMBER;
        while let Some(prev) = dp[pi][pj].prev {
            if let Some(action) = prev.action {
                ans.push(action);
            }
            pi = prev.pi;
            pj = prev.pj;
        }
        ans.reverse();
        Some(ans)
    }
    // action一回でのスコアの差分を返す関数
    fn eval_action(&self, action: Action, node: Node) -> Result<i32, ()> {
        let mut diff = 0;
        match action {
            Action::ToTemporary(from, to, len) => {
                let dep_len = self.departure[from].len();
                if dep_len < len || self.temporary[to].len() + len > TEMPORARY_LIMIT {
                    return Err(());
                }
                if let (Some(&a), Some(&b)) =
                    (self.departure[from].last(), self.temporary[to].first())
                    && a + 1 == b
                    && a % 10 != 9
                {
                    diff += NEXT_BOUNOUS - PLACE_BOUNOUS;
                }
                if dep_len > len {
                    let a = self.departure[from][dep_len - len - 1];
                    let b = self.departure[from][dep_len - len];
                    if a + 1 == b && a % 10 != 9 {
                        diff -= NEXT_BOUNOUS;
                    }
                } else if self.is_top_place[from] {
                    diff -= NEXT_BOUNOUS;
                }
                let top = self.departure[from][len - 1];
                for (i, dep) in node.top_dep.iter().enumerate() {
                    if (i != from && dep.abs_diff(top) == 1)
                        || (dep_len != len && top.abs_diff(self.departure[from][len]) == 1)
                    {
                        diff += PLACE_BOUNOUS;
                    }
                }
                Ok(diff)
            }
            Action::ToDeparture(from, to, len) => {
                let tmp_len = self.temporary[from].len();
                if tmp_len < len || self.departure[to].len() + len > DEPARTURE_LIMIT {
                    return Err(());
                }
                if let (Some(&a), Some(&b)) =
                    (self.departure[to].last(), self.temporary[from].first())
                    && a + 1 == b
                    && a % 10 != 9
                {
                    diff += NEXT_BOUNOUS;
                }
                if tmp_len > len {
                    let a = self.temporary[from][len - 1];
                    let b = self.temporary[from][len];
                    if a + 1 == b && a % 10 != 9 {
                        diff -= NEXT_BOUNOUS;
                    }
                }
                if self.departure[to].is_empty() && self.temporary[from][0] == (to * 10) as u8 {
                    diff += NEXT_BOUNOUS;
                }
                let top = self.temporary[from][len - 1];
                for (i, temp) in node.top_tmp.iter().enumerate() {
                    if (i != from && temp.abs_diff(top) == 1)
                        || (tmp_len != len && top.abs_diff(self.temporary[from][len]) == 1)
                    {
                        diff += PLACE_BOUNOUS;
                    }
                }
                Ok(diff)
            }
        }
    }
    fn apply_actions(&mut self, actions: Vec<Action>) {
        for &action in actions.iter() {
            match action {
                Action::ToDeparture(from, to, len) => {
                    self.departure[to].extend(self.temporary[from].drain(..len));
                }
                Action::ToTemporary(from, to, len) => {
                    let start = self.departure[from].len() - len;
                    let moved: Vec<_> = self.departure[from].drain(start..).collect();
                    self.temporary[to].splice(0..0, moved);
                }
            }
        }
    }
    fn rebuild_eval_cache(&mut self) {
        self.is_next_train = [false; TRAIN_NUMBER];
        self.is_top_place = [false; LINE_NUMBER];

        for (i, line) in self.departure.iter().enumerate() {
            if line.first() == Some(&((i * 10) as u8)) {
                for w in line.windows(2) {
                    if w[0] + 1 == w[1] && w[0] % 10 != 9 {
                        self.is_next_train[w[0] as usize] = true;
                    }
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
    score: i32,
    prev: Option<Prev>,
    top_tmp: [u8; LINE_NUMBER],
    top_dep: [u8; LINE_NUMBER],
}

impl Node {
    fn new() -> Self {
        Self {
            score: i32::MIN,
            prev: None,
            top_tmp: [0; LINE_NUMBER],
            top_dep: [0; LINE_NUMBER],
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
    diff: i32,
    action: Option<Action>,
    state: &State,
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
        dp[ni][nj].top_dep = dp[from.0][from.1].top_dep;
        dp[ni][nj].top_tmp = dp[from.0][from.1].top_tmp;
        match action {
            Some(Action::ToDeparture(from, to, len)) => {
                if state.temporary[from].len() == len {
                    dp[ni][nj].top_tmp[from] = TRAIN_NUMBER as u8;
                } else {
                    dp[ni][nj].top_tmp[from] = state.temporary[from][len]
                }
                dp[ni][nj].top_dep[to] = state.departure[to][len];
            }
            Some(Action::ToTemporary(from, to, len)) => {
                if state.temporary[to].len() == len {
                    dp[ni][nj].top_tmp[to] = TRAIN_NUMBER as u8;
                } else {
                    dp[ni][nj].top_tmp[to] = state.temporary[to][len]
                }
                dp[ni][nj].top_dep[from] = TRAIN_NUMBER as u8;
                dp[ni][nj].top_dep[from] = state.departure[from][len];
            }
            None => {}
        }
    }
}
