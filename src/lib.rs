use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Point {}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> Ordering {
        self.x
            .total_cmp(&other.x)
            .then_with(|| self.y.total_cmp(&other.y))
    }
}
impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}
#[derive(Debug, Clone, Copy)]
struct IndexedLine {
    id: usize,
    line: Line,
}
impl Ord for IndexedLine {
    fn cmp(&self, other: &Self) -> Ordering {
        self.line
            .start
            .y
            .partial_cmp(&other.line.start.y)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.id.cmp(&other.id))
    }
}

impl PartialOrd for IndexedLine {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for IndexedLine {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for IndexedLine {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EventType {
    Start(IndexedLine),
    End(IndexedLine),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Event {
    point: Point,
    event_type: EventType,
}
impl Ord for Event {
    fn cmp(&self, other: &Self) -> Ordering {
        // Draai other en self om zodat het linkste element eerst komt
        other
            .point
            .cmp(&self.point)
            .then_with(|| other.event_type.cmp(&self.event_type))
    }
}

impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
pub struct SweepLine {
    event_queue: BinaryHeap<Event>,
    active_lines: BTreeSet<IndexedLine>,
    next_id: usize,
    start_x: f64,
    result: f64,
}
impl SweepLine {
    const fn new() -> Self {
        Self {
            event_queue: BinaryHeap::new(),
            active_lines: BTreeSet::new(),
            next_id: 0,
            start_x: 0.0,
            result: 0.0,
        }
    }

    /// # Panics
    ///
    /// Will panic if a coordinate is NaN or infinite, or if the line is not horizontal.
    pub fn add_line(&mut self, mut line: Line) {
        assert!(
            [line.start.x, line.start.y, line.end.x, line.end.y]
                .iter()
                .all(|c| c.is_finite()),
            "Line coordinates must be finite"
        );

        assert!(
            (line.start.y - line.end.y).abs() < 1e-6,
            "Lines must be horizontal"
        );

        if line.start > line.end {
            std::mem::swap(&mut line.start, &mut line.end);
        }

        let indexed = IndexedLine {
            id: self.next_id,
            line,
        };

        self.next_id = self.next_id.wrapping_add(1);

        self.event_queue.push(Event {
            point: line.start,
            event_type: EventType::Start(indexed),
        });
        self.next_id = self.next_id.wrapping_add(1);

        self.event_queue.push(Event {
            point: line.end,
            event_type: EventType::End(indexed),
        });
    }

    pub fn run(&mut self) -> f64 {
        self.result = 0.0;
        self.start_x = 0.0;
        self.active_lines.clear();

        let mut events = self.event_queue.clone();
        while let Some(event) = events.pop() {
            self.process_event(event);
        }
        self.result
    }

    fn process_event(&mut self, event: Event) {
        let max_height = self
            .active_lines
            .last()
            .map_or(0.0, |active| active.line.start.y)
            .max(0.0); // height can't be negative

        let current_x = event.point.x;
        self.result += (current_x - self.start_x) * max_height;
        self.start_x = current_x;

        match event.event_type {
            EventType::Start(line) => {
                self.active_lines.insert(line);
            }
            EventType::End(line) => {
                self.active_lines.remove(&line);
            }
        }
    }
}
impl Default for SweepLine {
    fn default() -> Self {
        Self::new()
    }
}
