//! The area as a map (`data/map.toml`; `SPEC.md`, "Rooms, teaching, secrets, platforms"): the moves
//! in the order they are taught, the rooms, the ways between them and the moves their obstacles
//! need, and the lost pages.
//!
//! [`Map::check`] holds the map to the owner's rule, "all movement should be taught to the player
//! gradually and only that movement taught can overcome the obstacle" (`DECISIONS.md`, Nov 16). It
//! walks the map as a player can, in waves: each wave reaches every room the moves known so far
//! allow, then learns what those rooms teach. It reports:
//! - a wave that learns no move while one is still untaught, or more than one, or not the next in
//!   the decided order (so each move's room needs the move before it);
//! - a room, a page or the finale the walk never reaches;
//! - a move no way needs (taught but never used);
//! - a page reachable on the first visit to its room (it must wait for a move found later);
//! - a room from which, with the moves known on arriving, the finale can't be reached (a fall that
//!   strands the wanderer).
//!
//! Whether each obstacle's shape really needs its moves (and nothing less clears it) is checked
//! against the movement's reach once the moves are built (`docs/plan.md`, step 3).

use engine_agent::doc::{self, Entry, Item, Table};

/// The map's data, built in.
/// The map, built in: `map/vignette` in [`crate::data`].
pub fn map_text() -> &'static str {
    crate::data::text("map/vignette")
}

/// A set of moves, by their index in [`Map::moves`].
pub type Moves = u32;

#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub chapter: String,
    /// The move found and taught here.
    pub teaches: Option<usize>,
    pub shrine: bool,
    pub boss: bool,
    pub finale: bool,
    /// Its room file, once it is built (AgenticEngine track D step 3; its `DECISIONS.md`,
    /// 2026-11-30, "Track D step 3, lanternfold's room 1 and map").
    pub file: Option<String>,
}

/// A way between two rooms (indices into [`Map::rooms`]) and the moves its obstacles need.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub from: usize,
    pub to: usize,
    pub needs: Moves,
    /// Only from `from` to `to` (a fall).
    pub one_way: bool,
}

/// A lost page: its room, where in it, and the moves that reach it.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub room: usize,
    pub place: String,
    pub needs: Moves,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub moves: Vec<String>,
    pub start: usize,
    pub rooms: Vec<Room>,
    pub ways: Vec<Way>,
    pub pages: Vec<Page>,
}

/// One wave of the player's walk: the rooms first reached in it, and the moves learned there.
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub reached: Vec<usize>,
    pub learned: Moves,
}

/// The player's walk: its waves, and for each room the moves known when it is first reached (none
/// if never).
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub waves: Vec<Wave>,
    pub known_on_arrival: Vec<Option<Moves>>,
}

/// The built-in map.
pub fn map() -> Map {
    read(map_text()).expect("data/map.toml reads")
}

/// Reads a map from its TOML.
pub fn read(text: &str) -> Result<Map, String> {
    let root = doc::parse(text).map_err(|e| format!("map: {e}"))?;
    let moves = strings(&root, "moves")?;
    if moves.len() > 32 {
        return Err("map: at most 32 moves".into());
    }
    for (i, m) in moves.iter().enumerate() {
        if moves[..i].contains(m) {
            return Err(format!("map: the move {m} is listed twice"));
        }
    }
    let move_set = |table: &Table, key: &str| -> Result<Moves, String> {
        let mut set = 0;
        for name in strings(table, key)? {
            let i = moves
                .iter()
                .position(|m| *m == name)
                .ok_or_else(|| format!("map: no move named {name}"))?;
            set |= 1 << i;
        }
        Ok(set)
    };
    let mut rooms = Vec::new();
    for table in tables(&root, "room")? {
        let teaches = match table.get("teaches") {
            None => None,
            Some(_) => {
                let name = string(table, "teaches")?;
                Some(
                    moves
                        .iter()
                        .position(|m| *m == name)
                        .ok_or_else(|| format!("map: no move named {name}"))?,
                )
            }
        };
        let id = string(table, "id")?;
        if rooms.iter().any(|r: &Room| r.id == id) {
            return Err(format!("map: the room {id} is listed twice"));
        }
        rooms.push(Room {
            id,
            number: u32::try_from(int(table, "number")?).map_err(|e| format!("map: {e}"))?,
            name: string(table, "name")?,
            chapter: string(table, "chapter")?,
            teaches,
            shrine: flag(table, "shrine")?,
            boss: flag(table, "boss")?,
            finale: flag(table, "finale")?,
            file: match table.get("file") {
                None => None,
                Some(_) => Some(string(table, "file")?),
            },
        });
    }
    let room = |id: &str| -> Result<usize, String> {
        rooms
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| format!("map: no room named {id}"))
    };
    let start = room(&string(&root, "start")?)?;
    let mut ways = Vec::new();
    for table in tables(&root, "way")? {
        let between = strings(table, "between")?;
        let [a, b] = between.as_slice() else {
            return Err("map: a way is between two rooms".into());
        };
        ways.push(Way {
            from: room(a)?,
            to: room(b)?,
            needs: move_set(table, "needs")?,
            one_way: flag(table, "one_way")?,
        });
    }
    let mut pages = Vec::new();
    for table in tables(&root, "page")? {
        pages.push(Page {
            room: room(&string(table, "room")?)?,
            place: string(table, "place")?,
            needs: move_set(table, "needs")?,
        });
    }
    Ok(Map {
        moves,
        start,
        rooms,
        ways,
        pages,
    })
}

impl Map {
    /// The rooms reachable from `from` with the moves `known`, learning nothing on the way.
    pub fn reach(&self, from: usize, known: Moves) -> Vec<bool> {
        let mut seen = vec![false; self.rooms.len()];
        seen[from] = true;
        let mut stack = vec![from];
        while let Some(r) = stack.pop() {
            for way in &self.ways {
                if way.needs & !known != 0 {
                    continue;
                }
                let next = if way.from == r {
                    Some(way.to)
                } else if way.to == r && !way.one_way {
                    Some(way.from)
                } else {
                    None
                };
                if let Some(n) = next
                    && !seen[n]
                {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        seen
    }

    /// The player's walk from `from` knowing `known`, learning each reached room's move in waves.
    pub fn walk_from(&self, from: usize, known: Moves) -> Walk {
        let mut known = known;
        let mut arrival: Vec<Option<Moves>> = vec![None; self.rooms.len()];
        let mut waves = Vec::new();
        loop {
            let seen = self.reach(from, known);
            let reached: Vec<usize> = (0..self.rooms.len())
                .filter(|&r| seen[r] && arrival[r].is_none())
                .collect();
            for &r in &reached {
                arrival[r] = Some(known);
            }
            let learned = (0..self.rooms.len())
                .filter(|&r| seen[r])
                .filter_map(|r| self.rooms[r].teaches)
                .fold(0, |set, m| set | (1 << m))
                & !known;
            waves.push(Wave { reached, learned });
            if learned == 0 {
                break;
            }
            known |= learned;
        }
        Walk {
            waves,
            known_on_arrival: arrival,
        }
    }

    /// The player's walk from the start.
    pub fn walk(&self) -> Walk {
        self.walk_from(self.start, 0)
    }

    fn names(&self, set: Moves) -> String {
        let names: Vec<&str> = (0..self.moves.len())
            .filter(|&m| set & (1 << m) != 0)
            .map(|m| self.moves[m].as_str())
            .collect();
        if names.is_empty() {
            "nothing".into()
        } else {
            names.join(", ")
        }
    }

    /// Everything that breaks the teaching rule, as sentences; empty when the map holds to it.
    /// The ways (by index) whose two rooms are both built: they have room files.
    pub fn built_ways(&self) -> Vec<usize> {
        self.ways
            .iter()
            .enumerate()
            .filter(|(_, w)| self.rooms[w.from].file.is_some() && self.rooms[w.to].file.is_some())
            .map(|(i, _)| i)
            .collect()
    }

    /// The ways between built rooms, checked by their geometry (AgenticEngine track D step 3):
    /// until how such a way is crossed (from which area to which, through which exits) is
    /// decided, each is reported rather than passed over, so the first one built asks for it
    /// (mine). None are built today.
    pub fn check_built(&self) -> Vec<String> {
        self.built_ways()
            .into_iter()
            .map(|i| {
                let w = &self.ways[i];
                format!(
                    "the way between {} and {} joins two built rooms, but how a way between rooms \n                     is crossed isn't decided yet (AgenticEngine track D): ask",
                    self.rooms[w.from].name, self.rooms[w.to].name
                )
            })
            .collect()
    }

    pub fn check(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let all: Moves = if self.moves.len() == 32 {
            u32::MAX
        } else {
            (1 << self.moves.len()) - 1
        };
        for (m, name) in self.moves.iter().enumerate() {
            let rooms: Vec<&str> = self
                .rooms
                .iter()
                .filter(|r| r.teaches == Some(m))
                .map(|r| r.name.as_str())
                .collect();
            if rooms.len() != 1 {
                problems.push(format!(
                    "{name} is taught in {} rooms ({}), not one",
                    rooms.len(),
                    rooms.join(", ")
                ));
            }
        }
        let walk = self.walk();
        // One move a wave, in the decided order, until all are taught.
        for (next, wave) in walk.waves.iter().enumerate() {
            if wave.learned == 0 {
                break;
            }
            if wave.learned != 1 << next {
                let due = self.moves.get(next).map_or("nothing", |s| s.as_str());
                problems.push(if wave.learned.count_ones() > 1 {
                    format!(
                        "the walk learns {} together, where {due} comes next on its own",
                        self.names(wave.learned)
                    )
                } else {
                    format!(
                        "the walk learns {} where {due} comes next",
                        self.names(wave.learned)
                    )
                });
                break;
            }
        }
        let known = walk.waves.iter().fold(0, |set, wave| set | wave.learned);
        if known != all {
            problems.push(format!(
                "the walk never learns {}",
                self.names(all & !known)
            ));
        }
        for (r, room) in self.rooms.iter().enumerate() {
            if walk.known_on_arrival[r].is_none() {
                problems.push(format!("the walk never reaches {}", room.name));
            }
        }
        if !self.rooms.iter().any(|r| r.finale) {
            problems.push("no room is the finale".into());
        }
        // Every move is needed somewhere.
        for (m, name) in self.moves.iter().enumerate() {
            let needed = self.ways.iter().any(|w| w.needs & (1 << m) != 0)
                || self.pages.iter().any(|p| p.needs & (1 << m) != 0);
            if !needed {
                problems.push(format!("no way or page needs {name}, though it is taught"));
            }
        }
        // A page waits for a move the wanderer doesn't know on first coming to its room.
        for page in &self.pages {
            let room = &self.rooms[page.room].name;
            if page.needs == 0 {
                problems.push(format!("the page in {room} ({}) needs no move", page.place));
            }
            if let Some(arrived) = walk.known_on_arrival[page.room]
                && page.needs & !arrived == 0
            {
                problems.push(format!(
                    "the page in {room} ({}) can be reached on the first visit, knowing {}",
                    page.place,
                    self.names(arrived)
                ));
            }
        }
        // From every room, as the wanderer first comes to it, the finale can still be reached.
        if let Some(finale) = self.rooms.iter().position(|r| r.finale) {
            for (r, room) in self.rooms.iter().enumerate() {
                let Some(arrived) = walk.known_on_arrival[r] else {
                    continue;
                };
                let onward = self.walk_from(r, arrived);
                if onward.known_on_arrival[finale].is_none() {
                    problems.push(format!(
                        "from {}, knowing {}, the finale can't be reached",
                        room.name,
                        self.names(arrived)
                    ));
                }
            }
        }
        problems
    }

    /// The walk as lines a person reads: each wave's rooms and the move learned.
    pub fn report(&self) -> Vec<String> {
        let walk = self.walk();
        let mut lines = Vec::new();
        for (i, wave) in walk.waves.iter().enumerate() {
            let rooms: Vec<String> = wave
                .reached
                .iter()
                .map(|&r| format!("{} {}", self.rooms[r].number, self.rooms[r].name))
                .collect();
            lines.push(format!(
                "wave {}: reaches {}; learns {}",
                i + 1,
                if rooms.is_empty() {
                    "no new room".into()
                } else {
                    rooms.join(", ")
                },
                self.names(wave.learned)
            ));
        }
        for page in &self.pages {
            let arrived = walk.known_on_arrival[page.room].unwrap_or(0);
            lines.push(format!(
                "page in {} ({}): needs {}; first visit knows {}",
                self.rooms[page.room].name,
                page.place,
                self.names(page.needs),
                self.names(arrived)
            ));
        }
        lines
    }
}

fn get<'a>(table: &'a Table, key: &str) -> Result<&'a Entry, String> {
    table.get(key).ok_or_else(|| format!("map: missing {key}"))
}

fn string(table: &Table, key: &str) -> Result<String, String> {
    match &get(table, key)?.item {
        Item::Str(s) => Ok(s.clone()),
        _ => Err(format!("map: {key} must be a string")),
    }
}

fn int(table: &Table, key: &str) -> Result<i64, String> {
    match &get(table, key)?.item {
        Item::Int(i) => Ok(*i),
        _ => Err(format!("map: {key} must be a whole number")),
    }
}

/// A flag, false when absent.
fn flag(table: &Table, key: &str) -> Result<bool, String> {
    match table.get(key).map(|e| &e.item) {
        None => Ok(false),
        Some(Item::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("map: {key} must be true or false")),
    }
}

fn strings(table: &Table, key: &str) -> Result<Vec<String>, String> {
    match &get(table, key)?.item {
        Item::Array(array) => array
            .items
            .iter()
            .map(|e| match &e.item {
                Item::Str(s) => Ok(s.clone()),
                _ => Err(format!("map: {key} must hold strings")),
            })
            .collect(),
        _ => Err(format!("map: {key} must be a list")),
    }
}

fn tables<'a>(table: &'a Table, key: &str) -> Result<Vec<&'a Table>, String> {
    match &get(table, key)?.item {
        Item::Array(array) => array
            .items
            .iter()
            .map(|e| match &e.item {
                Item::Table(t) => Ok(t),
                _ => Err(format!("map: {key} must be [[{key}]] tables")),
            })
            .collect(),
        _ => Err(format!("map: {key} must be [[{key}]] tables")),
    }
}
