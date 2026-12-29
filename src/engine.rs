#![cfg_attr(not(test), no_std)]

pub const MAX_ZONES: usize = 8;
pub const MAX_MONITORS: usize = 8;
pub const MAX_SAVED_WINDOWS: usize = 32;
pub const MAX_TOPOLOGIES: usize = 4;
pub const MAX_LINKED_NEIGHBORS: usize = 8;
pub const MAX_GROUP_WINDOWS: usize = 16;

pub const EDGE_SNAP_TOLERANCE: i32 = 16;
pub const MIN_RESIZED_WIDTH: i32 = 220;
pub const MIN_RESIZED_HEIGHT: i32 = 140;
pub const TOP_EDGE_TRIGGER_PX: i32 = 10;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }
    pub const fn width(self) -> i32 {
        self.right - self.left
    }
    pub const fn height(self) -> i32 {
        self.bottom - self.top
    }
    pub const fn center_x(self) -> i32 {
        self.left + (self.right - self.left) / 2
    }
    pub const fn center_y(self) -> i32 {
        self.top + (self.bottom - self.top) / 2
    }
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Orientation {
    Landscape,
    Portrait,
}

impl Orientation {
    pub const fn from_rect(r: Rect) -> Self {
        if r.height() > r.width() {
            Orientation::Portrait
        } else {
            Orientation::Landscape
        }
    }

    pub const fn short_vi(self) -> &'static str {
        match self {
            Orientation::Landscape => "Ngang",
            Orientation::Portrait => "Dọc",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ZoneList {
    pub items: [Rect; MAX_ZONES],
    pub len: usize,
}

impl ZoneList {
    pub const fn empty() -> Self {
        Self { items: [Rect::new(0, 0, 0, 0); MAX_ZONES], len: 0 }
    }
    pub fn as_slice(&self) -> &[Rect] {
        &self.items[..self.len]
    }
    pub fn push(&mut self, r: Rect) {
        if self.len < MAX_ZONES {
            self.items[self.len] = r;
            self.len += 1;
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MonitorEntry {
    pub work: Rect,
    pub is_primary: bool,
}

impl MonitorEntry {
    pub const fn empty() -> Self {
        Self { work: Rect::new(0, 0, 0, 0), is_primary: false }
    }
    pub const fn orientation(self) -> Orientation {
        Orientation::from_rect(self.work)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MonitorList {
    pub items: [MonitorEntry; MAX_MONITORS],
    pub len: usize,
}

impl MonitorList {
    pub const fn empty() -> Self {
        Self { items: [MonitorEntry::empty(); MAX_MONITORS], len: 0 }
    }
    pub fn push(&mut self, entry: MonitorEntry) {
        if self.len < MAX_MONITORS {
            self.items[self.len] = entry;
            self.len += 1;
        }
    }
    pub fn sort_spatial(&mut self) {
        let mut i = 1;
        while i < self.len {
            let key = self.items[i];
            let mut j = i;
            while j > 0 {
                let prev = self.items[j - 1];
                let before = key.work.left < prev.work.left
                    || (key.work.left == prev.work.left && key.work.top < prev.work.top);
                if before {
                    self.items[j] = prev;
                    j -= 1;
                } else {
                    break;
                }
            }
            self.items[j] = key;
            i += 1;
        }
    }
    pub fn find_by_work(&self, work: Rect) -> Option<usize> {
        if self.len == 0 {
            return None;
        }
        let mut i = 0;
        while i < self.len {
            if self.items[i].work == work {
                return Some(i);
            }
            i += 1;
        }
        let cx = work.center_x();
        let cy = work.center_y();
        let mut best_idx = 0usize;
        let mut best_dist = i64::MAX;
        let mut k = 0;
        while k < self.len {
            let m = self.items[k].work;
            let dx = (cx - m.center_x()) as i64;
            let dy = (cy - m.center_y()) as i64;
            let d = dx * dx + dy * dy;
            if d < best_dist {
                best_dist = d;
                best_idx = k;
            }
            k += 1;
        }
        Some(best_idx)
    }
    pub fn find_first_with_orientation(&self, ori: Orientation) -> Option<usize> {
        let mut i = 0;
        while i < self.len {
            if self.items[i].orientation() == ori {
                return Some(i);
            }
            i += 1;
        }
        None
    }
    pub fn step_index(&self, current: usize, delta: isize) -> Option<usize> {
        if self.len <= 1 || current >= self.len {
            return None;
        }
        let len = self.len as isize;
        let next = ((current as isize + delta) % len + len) % len;
        Some(next as usize)
    }
    pub fn orientation_counts(&self) -> (usize, usize) {
        let mut land = 0usize;
        let mut port = 0usize;
        let mut i = 0;
        while i < self.len {
            match self.items[i].orientation() {
                Orientation::Landscape => land += 1,
                Orientation::Portrait => port += 1,
            }
            i += 1;
        }
        (land, port)
    }
    pub fn topology_signature(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut i = 0;
        while i < self.len {
            let r = self.items[i].work;
            for v in [r.left, r.top, r.right, r.bottom] {
                h ^= v as u32 as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            i += 1;
        }
        h ^= self.len as u64;
        h.wrapping_mul(0x0000_0100_0000_01b3)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    ThreeColumns = 0,
    TwoColumns = 1,
    WideLeft23 = 2,
    WideRight23 = 3,
    FourQuadrants = 4,
    PriorityGrid = 5,
}

impl LayoutKind {
    pub const ALL: [LayoutKind; 6] = [
        LayoutKind::ThreeColumns,
        LayoutKind::TwoColumns,
        LayoutKind::WideLeft23,
        LayoutKind::WideRight23,
        LayoutKind::FourQuadrants,
        LayoutKind::PriorityGrid,
    ];
    pub const fn from_index(idx: usize) -> LayoutKind {
        LayoutKind::ALL[idx % LayoutKind::ALL.len()]
    }
    pub const fn index(self) -> usize {
        self as usize
    }
    pub const fn next(self) -> LayoutKind {
        LayoutKind::from_index(self.index() + 1)
    }
    pub const fn label(self) -> &'static str {
        match self {
            LayoutKind::ThreeColumns => "3 Columns (1/3 | 1/3 | 1/3)",
            LayoutKind::TwoColumns => "2 Columns (1/2 | 1/2)",
            LayoutKind::WideLeft23 => "Wide Left (2/3 | 1/3)",
            LayoutKind::WideRight23 => "Wide Right (1/3 | 2/3)",
            LayoutKind::FourQuadrants => "4 Quadrants (2x2)",
            LayoutKind::PriorityGrid => "Priority Grid (1/4 | 1/2 | 1/4)",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PortraitLayoutKind {
    ThreeRows = 0,
    TwoRows = 1,
    TopHeavy23 = 2,
    BottomHeavy23 = 3,
    PriorityStack = 4,
    FourQuadrants = 5,
}

impl PortraitLayoutKind {
    pub const ALL: [PortraitLayoutKind; 6] = [
        PortraitLayoutKind::ThreeRows,
        PortraitLayoutKind::TwoRows,
        PortraitLayoutKind::TopHeavy23,
        PortraitLayoutKind::BottomHeavy23,
        PortraitLayoutKind::PriorityStack,
        PortraitLayoutKind::FourQuadrants,
    ];
    pub const fn from_index(idx: usize) -> PortraitLayoutKind {
        PortraitLayoutKind::ALL[idx % PortraitLayoutKind::ALL.len()]
    }
    pub const fn index(self) -> usize {
        self as usize
    }
    pub const fn next(self) -> PortraitLayoutKind {
        PortraitLayoutKind::from_index(self.index() + 1)
    }
    pub const fn label(self) -> &'static str {
        match self {
            PortraitLayoutKind::ThreeRows => "3 Rows (1/3 - 1/3 - 1/3)",
            PortraitLayoutKind::TwoRows => "2 Rows (1/2 - 1/2)",
            PortraitLayoutKind::TopHeavy23 => "Top Heavy (2/3 - 1/3)",
            PortraitLayoutKind::BottomHeavy23 => "Bottom Heavy (1/3 - 2/3)",
            PortraitLayoutKind::PriorityStack => "Priority Stack (1/4 - 1/2 - 1/4)",
            PortraitLayoutKind::FourQuadrants => "4 Quadrants (2x2)",
        }
    }
}

pub fn compute_zones(work: Rect, layout: LayoutKind) -> ZoneList {
    let mut out = ZoneList::empty();
    let (w, h, l, t, r, b) = (work.width(), work.height(), work.left, work.top, work.right, work.bottom);
    match layout {
        LayoutKind::ThreeColumns => {
            let x1 = l + w / 3;
            let x2 = l + (w * 2) / 3;
            out.push(Rect::new(l, t, x1, b));
            out.push(Rect::new(x1, t, x2, b));
            out.push(Rect::new(x2, t, r, b));
        }
        LayoutKind::TwoColumns => {
            let xm = l + w / 2;
            out.push(Rect::new(l, t, xm, b));
            out.push(Rect::new(xm, t, r, b));
        }
        LayoutKind::WideLeft23 => {
            let x1 = l + (w * 2) / 3;
            out.push(Rect::new(l, t, x1, b));
            out.push(Rect::new(x1, t, r, b));
        }
        LayoutKind::WideRight23 => {
            let x1 = l + w / 3;
            out.push(Rect::new(l, t, x1, b));
            out.push(Rect::new(x1, t, r, b));
        }
        LayoutKind::FourQuadrants => {
            let xm = l + w / 2;
            let ym = t + h / 2;
            out.push(Rect::new(l, t, xm, ym));
            out.push(Rect::new(xm, t, r, ym));
            out.push(Rect::new(l, ym, xm, b));
            out.push(Rect::new(xm, ym, r, b));
        }
        LayoutKind::PriorityGrid => {
            let x1 = l + w / 4;
            let x2 = l + (w * 3) / 4;
            out.push(Rect::new(l, t, x1, b));
            out.push(Rect::new(x1, t, x2, b));
            out.push(Rect::new(x2, t, r, b));
        }
    }
    out
}

pub fn compute_portrait_zones(work: Rect, layout: PortraitLayoutKind) -> ZoneList {
    let mut out = ZoneList::empty();
    let (w, h, l, t, r, b) = (work.width(), work.height(), work.left, work.top, work.right, work.bottom);
    match layout {
        PortraitLayoutKind::ThreeRows => {
            let y1 = t + h / 3;
            let y2 = t + (h * 2) / 3;
            out.push(Rect::new(l, t, r, y1));
            out.push(Rect::new(l, y1, r, y2));
            out.push(Rect::new(l, y2, r, b));
        }
        PortraitLayoutKind::TwoRows => {
            let ym = t + h / 2;
            out.push(Rect::new(l, t, r, ym));
            out.push(Rect::new(l, ym, r, b));
        }
        PortraitLayoutKind::TopHeavy23 => {
            let y1 = t + (h * 2) / 3;
            out.push(Rect::new(l, t, r, y1));
            out.push(Rect::new(l, y1, r, b));
        }
        PortraitLayoutKind::BottomHeavy23 => {
            let y1 = t + h / 3;
            out.push(Rect::new(l, t, r, y1));
            out.push(Rect::new(l, y1, r, b));
        }
        PortraitLayoutKind::PriorityStack => {
            let y1 = t + h / 4;
            let y2 = t + (h * 3) / 4;
            out.push(Rect::new(l, t, r, y1));
            out.push(Rect::new(l, y1, r, y2));
            out.push(Rect::new(l, y2, r, b));
        }
        PortraitLayoutKind::FourQuadrants => {
            let xm = l + w / 2;
            let ym = t + h / 2;
            out.push(Rect::new(l, t, xm, ym));
            out.push(Rect::new(xm, t, r, ym));
            out.push(Rect::new(l, ym, xm, b));
            out.push(Rect::new(xm, ym, r, b));
        }
    }
    out
}

pub fn compute_oriented_zones(work: Rect, land: LayoutKind, port: PortraitLayoutKind) -> ZoneList {
    match Orientation::from_rect(work) {
        Orientation::Landscape => compute_zones(work, land),
        Orientation::Portrait => compute_portrait_zones(work, port),
    }
}

pub const fn oriented_layout_label(ori: Orientation, land: LayoutKind, port: PortraitLayoutKind) -> &'static str {
    match ori {
        Orientation::Landscape => land.label(),
        Orientation::Portrait => port.label(),
    }
}

pub const fn clamp_zone_index(src_idx: usize, dst_len: usize) -> usize {
    if dst_len == 0 { 0 } else if src_idx >= dst_len { dst_len - 1 } else { src_idx }
}

const fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

pub fn compute_compensated_rect(target: Rect, win_rect: Rect, ext_frame: Rect) -> Rect {
    let pad_left = clamp_i32(ext_frame.left - win_rect.left, 0, 24);
    let pad_top = clamp_i32(ext_frame.top - win_rect.top, 0, 24);
    let pad_right = clamp_i32(win_rect.right - ext_frame.right, 0, 24);
    let pad_bottom = clamp_i32(win_rect.bottom - ext_frame.bottom, 0, 24);
    Rect {
        left: target.left - pad_left,
        top: target.top - pad_top,
        right: target.right + pad_right,
        bottom: target.bottom + pad_bottom,
    }
}

pub fn find_zone_at_point(zones: &[Rect], x: i32, y: i32) -> Option<usize> {
    let mut i = 0;
    while i < zones.len() {
        if zones[i].contains(x, y) {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn find_nearest_zone_index(zones: &[Rect], cx: i32, cy: i32) -> usize {
    let mut best_idx = 0usize;
    let mut best_dist = i64::MAX;
    let mut i = 0;
    while i < zones.len() {
        let z = zones[i];
        let dx = (cx - z.center_x()) as i64;
        let dy = (cy - z.center_y()) as i64;
        let d = dx * dx + dy * dy;
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
        i += 1;
    }
    best_idx
}

/// Windows 11 22H2 Top-Edge Drag trigger: activates Snap Overlay when dragging a window
/// up to the top-center strip (`y <= work.top + 10`, middle 70% width) without holding Shift.
pub const fn is_top_edge_snap_trigger(x: i32, y: i32, work: Rect) -> bool {
    let margin = work.width() * 15 / 100;
    y >= work.top
        && y <= work.top + TOP_EDGE_TRIGGER_PX
        && x >= work.left + margin
        && x <= work.right - margin
}

// === Multi-Topology Display Memory (Windows 11 21H2 Backport) ===

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SavedWindow {
    pub hwnd_raw: usize,
    pub rect: Rect,
    pub is_zoomed: bool,
    pub auto_minimized: bool,
}

impl SavedWindow {
    pub const fn empty() -> Self {
        Self { hwnd_raw: 0, rect: Rect::new(0, 0, 0, 0), is_zoomed: false, auto_minimized: false }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WindowSnapshot {
    pub items: [SavedWindow; MAX_SAVED_WINDOWS],
    pub len: usize,
    pub monitor_count: usize,
    pub monitor_sig: u64,
}

impl WindowSnapshot {
    pub const fn empty() -> Self {
        Self {
            items: [SavedWindow::empty(); MAX_SAVED_WINDOWS],
            len: 0,
            monitor_count: 0,
            monitor_sig: 0,
        }
    }
    pub fn clear(&mut self, monitor_count: usize, monitor_sig: u64) {
        self.len = 0;
        self.monitor_count = monitor_count;
        self.monitor_sig = monitor_sig;
    }
    pub fn push(&mut self, w: SavedWindow) {
        if self.len < MAX_SAVED_WINDOWS {
            self.items[self.len] = w;
            self.len += 1;
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct TopologyBank {
    pub slots: [WindowSnapshot; MAX_TOPOLOGIES],
    pub len: usize,
    pub last_multi_sig: u64,
}

impl TopologyBank {
    pub const fn empty() -> Self {
        Self { slots: [WindowSnapshot::empty(); MAX_TOPOLOGIES], len: 0, last_multi_sig: 0 }
    }
    pub fn upsert(&mut self, snap: WindowSnapshot) {
        if snap.monitor_count < 2 || snap.len == 0 {
            return;
        }
        self.last_multi_sig = snap.monitor_sig;
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == snap.monitor_sig {
                self.slots[i] = snap;
                return;
            }
            i += 1;
        }
        if self.len < MAX_TOPOLOGIES {
            self.slots[self.len] = snap;
            self.len += 1;
        } else {
            let mut k = 1;
            while k < MAX_TOPOLOGIES {
                self.slots[k - 1] = self.slots[k];
                k += 1;
            }
            self.slots[MAX_TOPOLOGIES - 1] = snap;
        }
    }
    pub fn find_for_topology(&self, sig: u64, mon_count: usize) -> Option<&WindowSnapshot> {
        if mon_count < 2 {
            return None;
        }
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == sig && self.slots[i].len > 0 {
                return Some(&self.slots[i]);
            }
            i += 1;
        }
        let mut j = self.len;
        while j > 0 {
            j -= 1;
            if self.slots[j].monitor_count == mon_count && self.slots[j].len > 0 {
                return Some(&self.slots[j]);
            }
        }
        None
    }
    pub fn find_last_mut(&mut self) -> Option<&mut WindowSnapshot> {
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == self.last_multi_sig {
                return Some(&mut self.slots[i]);
            }
            i += 1;
        }
        if self.len > 0 { Some(&mut self.slots[self.len - 1]) } else { None }
    }
    pub fn max_saved_monitor_count(&self) -> usize {
        let mut best = 0usize;
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_count > best {
                best = self.slots[i].monitor_count;
            }
            i += 1;
        }
        best
    }
    pub fn active_saved_window_count(&self) -> usize {
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == self.last_multi_sig {
                return self.slots[i].len;
            }
            i += 1;
        }
        if self.len > 0 { self.slots[self.len - 1].len } else { 0 }
    }
}

pub fn rect_visible_on_monitors(rect: Rect, mons: &MonitorList) -> bool {
    let cx = rect.center_x();
    let cy = rect.center_y();
    let mut i = 0;
    while i < mons.len {
        if mons.items[i].work.contains(cx, cy) {
            return true;
        }
        i += 1;
    }
    false
}

pub const fn should_capture_snapshot(
    current_mon_count: usize,
    session_locked: bool,
    display_off: bool,
    suspended: bool,
    restore_pending: bool,
) -> bool {
    if session_locked || display_off || suspended || restore_pending {
        return false;
    }
    current_mon_count >= 2
}

pub const fn window_needs_restore(cur_rect: Rect, cur_zoomed: bool, saved: SavedWindow) -> bool {
    if saved.auto_minimized || cur_zoomed != saved.is_zoomed {
        return true;
    }
    let dl = (cur_rect.left - saved.rect.left).abs();
    let dt = (cur_rect.top - saved.rect.top).abs();
    let dr = (cur_rect.right - saved.rect.right).abs();
    let db = (cur_rect.bottom - saved.rect.bottom).abs();
    dl > 4 || dt > 4 || dr > 4 || db > 4
}

// === Shared-Edge Split Resize & Snap Group Discovery (Windows 11 Snap Groups) ===

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SharedEdge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LinkedNeighbor {
    pub hwnd_raw: usize,
    pub edge: SharedEdge,
    pub orig_vis: Rect,
    pub orig_outer: Rect,
    pub last_vis: Rect,
}

impl LinkedNeighbor {
    pub const fn empty() -> Self {
        Self {
            hwnd_raw: 0,
            edge: SharedEdge::Right,
            orig_vis: Rect::new(0, 0, 0, 0),
            orig_outer: Rect::new(0, 0, 0, 0),
            last_vis: Rect::new(0, 0, 0, 0),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct LinkedNeighborList {
    pub items: [LinkedNeighbor; MAX_LINKED_NEIGHBORS],
    pub len: usize,
}

impl LinkedNeighborList {
    pub const fn empty() -> Self {
        Self { items: [LinkedNeighbor::empty(); MAX_LINKED_NEIGHBORS], len: 0 }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    pub fn push(&mut self, nb: LinkedNeighbor) {
        if self.len < MAX_LINKED_NEIGHBORS {
            self.items[self.len] = nb;
            self.len += 1;
        }
    }
}

const fn interval_overlap(a0: i32, a1: i32, b0: i32, b1: i32) -> i32 {
    let lo = if a0 > b0 { a0 } else { b0 };
    let hi = if a1 < b1 { a1 } else { b1 };
    if hi > lo { hi - lo } else { 0 }
}

pub const fn detect_shared_edge(active_vis: Rect, neighbor_vis: Rect) -> Option<SharedEdge> {
    let v_ov = interval_overlap(active_vis.top, active_vis.bottom, neighbor_vis.top, neighbor_vis.bottom);
    let min_h = if active_vis.height() < neighbor_vis.height() { active_vis.height() } else { neighbor_vis.height() };
    if min_h > 0 && v_ov * 100 >= min_h * 35 {
        if (neighbor_vis.left - active_vis.right).abs() <= EDGE_SNAP_TOLERANCE {
            return Some(SharedEdge::Right);
        }
        if (neighbor_vis.right - active_vis.left).abs() <= EDGE_SNAP_TOLERANCE {
            return Some(SharedEdge::Left);
        }
    }
    let h_ov = interval_overlap(active_vis.left, active_vis.right, neighbor_vis.left, neighbor_vis.right);
    let min_w = if active_vis.width() < neighbor_vis.width() { active_vis.width() } else { neighbor_vis.width() };
    if min_w > 0 && h_ov * 100 >= min_w * 35 {
        if (neighbor_vis.top - active_vis.bottom).abs() <= EDGE_SNAP_TOLERANCE {
            return Some(SharedEdge::Bottom);
        }
        if (neighbor_vis.bottom - active_vis.top).abs() <= EDGE_SNAP_TOLERANCE {
            return Some(SharedEdge::Top);
        }
    }
    None
}

pub const fn compute_synced_neighbor_rect(orig: Rect, cur: Rect, nb: LinkedNeighbor) -> Option<Rect> {
    if cur.width() == orig.width() && cur.height() == orig.height() {
        return None;
    }
    match nb.edge {
        SharedEdge::Right => {
            if cur.right == orig.right || nb.orig_vis.right - cur.right < MIN_RESIZED_WIDTH {
                return None;
            }
            Some(Rect::new(cur.right, nb.orig_vis.top, nb.orig_vis.right, nb.orig_vis.bottom))
        }
        SharedEdge::Left => {
            if cur.left == orig.left || cur.left - nb.orig_vis.left < MIN_RESIZED_WIDTH {
                return None;
            }
            Some(Rect::new(nb.orig_vis.left, nb.orig_vis.top, cur.left, nb.orig_vis.bottom))
        }
        SharedEdge::Bottom => {
            if cur.bottom == orig.bottom || nb.orig_vis.bottom - cur.bottom < MIN_RESIZED_HEIGHT {
                return None;
            }
            Some(Rect::new(nb.orig_vis.left, cur.bottom, nb.orig_vis.right, nb.orig_vis.bottom))
        }
        SharedEdge::Top => {
            if cur.top == orig.top || cur.top - nb.orig_vis.top < MIN_RESIZED_HEIGHT {
                return None;
            }
            Some(Rect::new(nb.orig_vis.left, nb.orig_vis.top, nb.orig_vis.right, cur.top))
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WindowBox {
    pub hwnd_raw: usize,
    pub vis: Rect,
}

impl WindowBox {
    pub const fn empty() -> Self {
        Self { hwnd_raw: 0, vis: Rect::new(0, 0, 0, 0) }
    }
}

/// BFS over flush shared edges to discover the full connected Snap Group containing `seed_idx`.
/// Returns number of members written into `out_indices`.
pub fn find_snap_group_members(
    windows: &[WindowBox],
    seed_idx: usize,
    out_indices: &mut [usize; MAX_GROUP_WINDOWS],
) -> usize {
    if seed_idx >= windows.len() || windows.is_empty() {
        return 0;
    }
    let mut visited = [false; MAX_GROUP_WINDOWS];
    let limit = if windows.len() < MAX_GROUP_WINDOWS { windows.len() } else { MAX_GROUP_WINDOWS };
    if seed_idx >= limit {
        return 0;
    }
    let mut count = 0usize;
    let mut head = 0usize;
    visited[seed_idx] = true;
    out_indices[count] = seed_idx;
    count += 1;

    while head < count {
        let cur = out_indices[head];
        head += 1;
        let mut j = 0;
        while j < limit {
            if !visited[j] && detect_shared_edge(windows[cur].vis, windows[j].vis).is_some() {
                visited[j] = true;
                if count < MAX_GROUP_WINDOWS {
                    out_indices[count] = j;
                    count += 1;
                }
            }
            j += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_and_portrait_zero_seam_coverage() {
        let land = Rect::new(0, 0, 1920, 1040);
        for l in LayoutKind::ALL {
            let z = compute_zones(land, l);
            let area: i64 = z.as_slice().iter().map(|r| r.width() as i64 * r.height() as i64).sum();
            assert_eq!(area, land.width() as i64 * land.height() as i64);
        }
        let port = Rect::new(-1440, 0, 0, 2520);
        assert_eq!(Orientation::from_rect(port), Orientation::Portrait);
        for p in PortraitLayoutKind::ALL {
            let z = compute_portrait_zones(port, p);
            let area: i64 = z.as_slice().iter().map(|r| r.width() as i64 * r.height() as i64).sum();
            assert_eq!(area, port.width() as i64 * port.height() as i64);
        }
    }

    #[test]
    fn top_edge_drag_trigger_respects_center_strip() {
        let work = Rect::new(0, 0, 1920, 1040);
        assert!(is_top_edge_snap_trigger(960, 2, work));   // top center -> trigger!
        assert!(is_top_edge_snap_trigger(400, 10, work));  // within 10px strip -> trigger!
        assert!(!is_top_edge_snap_trigger(960, 40, work)); // too low
        assert!(!is_top_edge_snap_trigger(50, 2, work));   // far corner -> no accidental trigger
        assert!(!is_top_edge_snap_trigger(1900, 2, work)); // close button corner -> safe!
    }

    #[test]
    fn shared_edge_split_resize_and_snap_group_bfs() {
        // 3 side-by-side windows + 1 unrelated floating window
        let w = [
            WindowBox { hwnd_raw: 1, vis: Rect::new(0, 0, 640, 1040) },
            WindowBox { hwnd_raw: 2, vis: Rect::new(640, 0, 1280, 1040) },
            WindowBox { hwnd_raw: 3, vis: Rect::new(1280, 0, 1920, 1040) },
            WindowBox { hwnd_raw: 4, vis: Rect::new(200, 200, 500, 500) },
        ];
        let mut group = [0usize; MAX_GROUP_WINDOWS];
        let n = find_snap_group_members(&w, 0, &mut group);
        assert_eq!(n, 3); // Windows 1, 2, 3 form one connected Snap Group; floating window 4 excluded!

        // Vertical resize on Portrait 2-row stack
        let top = Rect::new(0, 0, 1440, 1280);
        let bot = Rect::new(0, 1280, 1440, 2560);
        assert_eq!(detect_shared_edge(top, bot), Some(SharedEdge::Bottom));
        let nb = LinkedNeighbor { hwnd_raw: 2, edge: SharedEdge::Bottom, orig_vis: bot, orig_outer: bot, last_vis: bot };
        assert_eq!(
            compute_synced_neighbor_rect(top, Rect::new(0, 0, 1440, 1500), nb),
            Some(Rect::new(0, 1500, 1440, 2560))
        );
    }

    #[test]
    fn multi_topology_bank_and_minimize_on_unplug_detection() {
        let mut dual = MonitorList::empty();
        dual.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1040), is_primary: true });
        dual.push(MonitorEntry { work: Rect::new(1920, 0, 3360, 2520), is_primary: false });
        dual.sort_spatial();

        let mut single = MonitorList::empty();
        single.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1040), is_primary: true });

        let win_on_portrait = Rect::new(1920, 0, 3360, 1260);
        assert!(rect_visible_on_monitors(win_on_portrait, &dual));
        assert!(!rect_visible_on_monitors(win_on_portrait, &single)); // detected as missing monitor -> eligible to auto-minimize!

        let mut bank = TopologyBank::empty();
        let mut snap = WindowSnapshot::empty();
        snap.clear(2, dual.topology_signature());
        snap.push(SavedWindow { hwnd_raw: 99, rect: win_on_portrait, is_zoomed: false, auto_minimized: true });
        bank.upsert(snap);
        assert!(window_needs_restore(Rect::new(0, 0, 100, 100), false, snap.items[0]));
        assert_eq!(bank.find_for_topology(dual.topology_signature(), 2).unwrap().len, 1);
    }
}
