#![cfg_attr(not(test), no_std)]

pub const MAX_ZONES: usize = 8;
pub const MAX_MONITORS: usize = 8;
pub const MAX_SAVED_WINDOWS: usize = 64;
pub const MAX_TOPOLOGIES: usize = 8;
pub const MAX_LINKED_NEIGHBORS: usize = 16;
pub const MAX_GROUP_WINDOWS: usize = 32;

pub const EDGE_SNAP_TOLERANCE: i32 = 16;
pub const SEAM_HOVER_TOLERANCE: i32 = 14;
pub const SPLITTER_THICKNESS: i32 = 14;
pub const SPLITTER_LENGTH: i32 = 112;
pub const MIN_RESIZED_WIDTH: i32 = 220;
pub const MIN_RESIZED_HEIGHT: i32 = 140;
pub const TOP_EDGE_TRIGGER_PX: i32 = 10;

pub const fn scale_by_dpi(px_at_96: i32, dpi: u32) -> i32 {
    let d = if dpi < 96 { 96 } else if dpi > 384 { 384 } else { dpi };
    (px_at_96 * (d as i32) + 48) / 96
}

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

/// Prevent DWM invisible-border compensation (-8px) from spilling across an inter-monitor seam
/// onto an adjacent monitor (which causes shadow bleed AND Windows 10 mixed-DPI SetWindowPos
/// height distortion when crossing into a neighboring monitor with a different DPI!).
pub fn clamp_compensated_for_adjacent_monitors(
    target: Rect,
    compensated: Rect,
    work: Rect,
    mons: &MonitorList,
) -> Rect {
    let mut out = compensated;
    let mut has_left = false;
    let mut has_right = false;
    let mut has_top = false;
    let mut has_bottom = false;
    let mut i = 0;
    while i < mons.len {
        let m = mons.items[i].work;
        if m != work {
            let v_ov = interval_overlap(m.top, m.bottom, work.top, work.bottom);
            let h_ov = interval_overlap(m.left, m.right, work.left, work.right);
            if v_ov > 0 {
                if (m.right - work.left).abs() <= 24 { has_left = true; }
                if (m.left - work.right).abs() <= 24 { has_right = true; }
            }
            if h_ov > 0 {
                if (m.bottom - work.top).abs() <= 24 { has_top = true; }
                if (m.top - work.bottom).abs() <= 24 { has_bottom = true; }
            }
        }
        i += 1;
    }
    if has_left && out.left < work.left && target.left >= work.left {
        out.left = target.left;
    }
    if has_right && out.right > work.right && target.right <= work.right {
        out.right = target.right;
    }
    if has_top && out.top < work.top && target.top >= work.top {
        out.top = target.top;
    }
    if has_bottom && out.bottom > work.bottom && target.bottom <= work.bottom {
        out.bottom = target.bottom;
    }
    out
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
    pub pid: u32,
    pub create_time_lo: u32,
    pub create_time_hi: u32,
    pub class_hash: u64,
    pub rect: Rect,
    pub normal_rect: Rect,
    pub has_normal_rect: bool,
    pub is_zoomed: bool,
    pub auto_minimized: bool,
}

impl SavedWindow {
    pub const fn empty() -> Self {
        Self {
            hwnd_raw: 0,
            pid: 0,
            create_time_lo: 0,
            create_time_hi: 0,
            class_hash: 0,
            rect: Rect::new(0, 0, 0, 0),
            normal_rect: Rect::new(0, 0, 0, 0),
            has_normal_rect: false,
            is_zoomed: false,
            auto_minimized: false,
        }
    }
    /// Strict identity match: requires valid PID, non-zero ProcessCreationTime, AND matching window class hash.
    pub const fn matches_identity(self, pid: u32, ct_lo: u32, ct_hi: u32, class_hash: u64) -> bool {
        if self.pid == 0 || pid == 0 || self.pid != pid {
            return false;
        }
        if (self.create_time_lo == 0 && self.create_time_hi == 0) || (ct_lo == 0 && ct_hi == 0) {
            return false;
        }
        if self.create_time_lo != ct_lo || self.create_time_hi != ct_hi {
            return false;
        }
        self.class_hash != 0 && self.class_hash == class_hash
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
    pub fn upsert(&mut self, snap: &WindowSnapshot) {
        if snap.monitor_count < 2 || snap.len == 0 {
            return;
        }
        self.last_multi_sig = snap.monitor_sig;
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == snap.monitor_sig {
                self.slots[i] = *snap;
                return;
            }
            i += 1;
        }
        if self.len < MAX_TOPOLOGIES {
            self.slots[self.len] = *snap;
            self.len += 1;
        } else {
            let mut k = 1;
            while k < MAX_TOPOLOGIES {
                self.slots[k - 1] = self.slots[k];
                k += 1;
            }
            self.slots[MAX_TOPOLOGIES - 1] = *snap;
        }
    }
    pub fn find_for_topology(&self, sig: u64, mon_count: usize) -> Option<&WindowSnapshot> {
        if mon_count < 2 {
            return None;
        }
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == sig
                && self.slots[i].monitor_count == mon_count
                && self.slots[i].len > 0
            {
                return Some(&self.slots[i]);
            }
            i += 1;
        }
        // Strict topology match only: never blindly fall back by monitor count across different docks!
        None
    }
    pub fn find_for_topology_mut(&mut self, sig: u64, mon_count: usize) -> Option<&mut WindowSnapshot> {
        if mon_count < 2 {
            return None;
        }
        let mut i = 0;
        while i < self.len {
            if self.slots[i].monitor_sig == sig
                && self.slots[i].monitor_count == mon_count
                && self.slots[i].len > 0
            {
                return Some(&mut self.slots[i]);
            }
            i += 1;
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
    let w = rect.width();
    let h = rect.height();
    if w <= 0 || h <= 0 {
        return false;
    }
    let total_area = (w as i64) * (h as i64);
    let mut visible_area = 0i64;
    let mut i = 0;
    while i < mons.len {
        let m = mons.items[i].work;
        let ox = interval_overlap(rect.left, rect.right, m.left, m.right) as i64;
        let oy = interval_overlap(rect.top, rect.bottom, m.top, m.bottom) as i64;
        visible_area += ox * oy;
        i += 1;
    }
    // Visible if at least 25% of the window area intersects active monitors (handles wide CAD windows)
    visible_area * 4 >= total_area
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
    let nb_modified = nb.last_vis.left != nb.orig_vis.left
        || nb.last_vis.top != nb.orig_vis.top
        || nb.last_vis.right != nb.orig_vis.right
        || nb.last_vis.bottom != nb.orig_vis.bottom;
    if cur.width() == orig.width() && cur.height() == orig.height() {
        // Pure move with untouched neighbor -> ignore; dragged back to origin or Esc-cancelled -> restore!
        return if nb_modified { Some(nb.orig_vis) } else { None };
    }
    match nb.edge {
        SharedEdge::Right => {
            if cur.right == orig.right {
                return if nb_modified { Some(nb.orig_vis) } else { None };
            }
            if nb.orig_vis.right - cur.right < MIN_RESIZED_WIDTH {
                return None;
            }
            Some(Rect::new(cur.right, nb.orig_vis.top, nb.orig_vis.right, nb.orig_vis.bottom))
        }
        SharedEdge::Left => {
            if cur.left == orig.left {
                return if nb_modified { Some(nb.orig_vis) } else { None };
            }
            if cur.left - nb.orig_vis.left < MIN_RESIZED_WIDTH {
                return None;
            }
            Some(Rect::new(nb.orig_vis.left, nb.orig_vis.top, cur.left, nb.orig_vis.bottom))
        }
        SharedEdge::Bottom => {
            if cur.bottom == orig.bottom {
                return if nb_modified { Some(nb.orig_vis) } else { None };
            }
            if nb.orig_vis.bottom - cur.bottom < MIN_RESIZED_HEIGHT {
                return None;
            }
            Some(Rect::new(nb.orig_vis.left, cur.bottom, nb.orig_vis.right, nb.orig_vis.bottom))
        }
        SharedEdge::Top => {
            if cur.top == orig.top {
                return if nb_modified { Some(nb.orig_vis) } else { None };
            }
            if cur.top - nb.orig_vis.top < MIN_RESIZED_HEIGHT {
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
    pub outer: Rect,
    pub is_snappable: bool,
}

impl WindowBox {
    pub const fn empty() -> Self {
        Self { hwnd_raw: 0, vis: Rect::new(0, 0, 0, 0), outer: Rect::new(0, 0, 0, 0), is_snappable: false }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SeamAxis {
    Vertical,   // seam is vertical line (x = coord); drag Left/Right <-> to resize side-by-side windows
    Horizontal, // seam is horizontal line (y = coord); drag Up/Down ^v to resize stacked windows
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SeamSideWindow {
    pub hwnd_raw: usize,
    pub orig_vis: Rect,
    pub orig_outer: Rect,
    pub is_before: bool, // true = Left (Vertical) or Top (Horizontal); false = Right or Bottom
}

impl SeamSideWindow {
    pub const fn empty() -> Self {
        Self {
            hwnd_raw: 0,
            orig_vis: Rect::new(0, 0, 0, 0),
            orig_outer: Rect::new(0, 0, 0, 0),
            is_before: true,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ActiveSeam {
    pub axis: SeamAxis,
    pub coord: i32,
    pub span_start: i32,
    pub span_end: i32,
    pub dpi: u32,
    pub min_coord: i32,
    pub max_coord: i32,
    pub bar_rect: Rect,
    pub members: [SeamSideWindow; MAX_LINKED_NEIGHBORS],
    pub member_len: usize,
}

impl ActiveSeam {
    pub const fn empty() -> Self {
        Self {
            axis: SeamAxis::Vertical,
            coord: 0,
            span_start: 0,
            span_end: 0,
            dpi: 96,
            min_coord: 0,
            max_coord: 0,
            bar_rect: Rect::new(0, 0, 0, 0),
            members: [SeamSideWindow::empty(); MAX_LINKED_NEIGHBORS],
            member_len: 0,
        }
    }

    pub fn compute_bar_rect(&self, coord: i32, anchor: i32) -> Rect {
        let thick = scale_by_dpi(SPLITTER_THICKNESS, self.dpi);
        let target_len = scale_by_dpi(SPLITTER_LENGTH, self.dpi);
        let min_len = scale_by_dpi(40, self.dpi);
        let half_t = thick / 2;
        let span = self.span_end - self.span_start;
        let len = if span < target_len { if span > min_len { span } else { min_len } } else { target_len };
        let half_l = len / 2;
        let lo = self.span_start + half_l;
        let hi = self.span_end - half_l;
        let c = if lo <= hi { clamp_i32(anchor, lo, hi) } else { (self.span_start + self.span_end) / 2 };
        match self.axis {
            SeamAxis::Vertical => Rect::new(coord - half_t, c - half_l, coord + half_t, c + half_l),
            SeamAxis::Horizontal => Rect::new(c - half_l, coord - half_t, c + half_l, coord + half_t),
        }
    }
}

/// Find top Z-order window in `windows` (top-to-bottom, INCLUDING maximized/fullscreen occluders!) containing `(x, y)`.
fn top_window_at(windows: &[WindowBox], x: i32, y: i32) -> Option<usize> {
    let mut i = 0;
    while i < windows.len() {
        if windows[i].vis.contains(x, y) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Detect a visible, unoccluded shared Vertical (`<->`) or Horizontal (`^v`) seam near cursor `(px, py)`.
/// - Rejects occluded seams (e.g. a Maximized browser or borderless fullscreen game in front!).
/// - Transitively expands along contiguous collinear seams to handle 3-window T-junctions & 4-quadrant crosses!
/// - Scales hit tolerance & splitter dimensions to monitor `dpi`.
pub fn detect_seam_at_cursor(windows: &[WindowBox], px: i32, py: i32, dpi: u32) -> Option<ActiveSeam> {
    let n = windows.len();
    if n < 2 {
        return None;
    }
    let probe = scale_by_dpi(18, dpi);
    let hover_tol = scale_by_dpi(SEAM_HOVER_TOLERANCE, dpi);
    let edge_tol = scale_by_dpi(EDGE_SNAP_TOLERANCE, dpi);

    // 1. Probe Vertical seam: check topmost visible window (including occluders!) to the left & right of cursor
    if let (Some(li), Some(ri)) = (top_window_at(windows, px - probe, py), top_window_at(windows, px + probe, py)) {
        if li != ri && windows[li].is_snappable && windows[ri].is_snappable {
            let lw = windows[li].vis;
            let rw = windows[ri].vis;
            if (rw.left - lw.right).abs() <= edge_tol {
                let seam_x = (lw.right + rw.left) / 2;
                if (px - seam_x).abs() <= hover_tol {
                    let mut seam = ActiveSeam::empty();
                    seam.axis = SeamAxis::Vertical;
                    seam.coord = seam_x;
                    seam.dpi = dpi;
                    // Transitively expand vertical seam span across connected T-junction branches!
                    let mut exp_start = if lw.top < rw.top { lw.top } else { rw.top };
                    let mut exp_end = if lw.bottom > rw.bottom { lw.bottom } else { rw.bottom };
                    let mut included = [false; MAX_GROUP_WINDOWS];
                    let limit = if n < MAX_GROUP_WINDOWS { n } else { MAX_GROUP_WINDOWS };
                    included[li] = true;
                    included[ri] = true;

                    let mut changed = true;
                    while changed {
                        changed = false;
                        let mut k = 0;
                        while k < limit {
                            if !included[k] && windows[k].is_snappable {
                                let wb = windows[k].vis;
                                let is_left_side = (wb.right - seam_x).abs() <= edge_tol;
                                let is_right_side = (wb.left - seam_x).abs() <= edge_tol;
                                if (is_left_side || is_right_side)
                                    && interval_overlap(wb.top, wb.bottom, exp_start, exp_end) > 20
                                {
                                    // Z-order visibility guard (P1-NEW-05): candidate MUST be visibly topmost on its side!
                                    let sample_x = if is_left_side { seam_x - probe } else { seam_x + probe };
                                    let sample_y = wb.center_y();
                                    if top_window_at(windows, sample_x, sample_y) == Some(k) {
                                        included[k] = true;
                                        if wb.top < exp_start { exp_start = wb.top; }
                                        if wb.bottom > exp_end { exp_end = wb.bottom; }
                                        changed = true;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }

                    seam.span_start = if lw.top > rw.top { lw.top } else { rw.top };
                    seam.span_end = if lw.bottom < rw.bottom { lw.bottom } else { rw.bottom };
                    seam.min_coord = i32::MIN;
                    seam.max_coord = i32::MAX;

                    let mut k = 0;
                    while k < limit && seam.member_len < MAX_LINKED_NEIGHBORS {
                        if included[k] {
                            let wb = windows[k];
                            if (wb.vis.right - seam_x).abs() <= edge_tol {
                                let lo = wb.vis.left + MIN_RESIZED_WIDTH;
                                if lo > seam.min_coord { seam.min_coord = lo; }
                                seam.members[seam.member_len] = SeamSideWindow {
                                    hwnd_raw: wb.hwnd_raw, orig_vis: wb.vis, orig_outer: wb.outer, is_before: true,
                                };
                                seam.member_len += 1;
                            } else if (wb.vis.left - seam_x).abs() <= edge_tol {
                                let hi = wb.vis.right - MIN_RESIZED_WIDTH;
                                if hi < seam.max_coord { seam.max_coord = hi; }
                                seam.members[seam.member_len] = SeamSideWindow {
                                    hwnd_raw: wb.hwnd_raw, orig_vis: wb.vis, orig_outer: wb.outer, is_before: false,
                                };
                                seam.member_len += 1;
                            }
                        }
                        k += 1;
                    }
                    if seam.member_len >= 2 && seam.min_coord <= seam.max_coord {
                        seam.bar_rect = seam.compute_bar_rect(seam_x, py);
                        return Some(seam);
                    }
                }
            }
        }
    }

    // 2. Probe Horizontal seam: check topmost visible window (including occluders!) above & below cursor
    if let (Some(ti), Some(bi)) = (top_window_at(windows, px, py - probe), top_window_at(windows, px, py + probe)) {
        if ti != bi && windows[ti].is_snappable && windows[bi].is_snappable {
            let tw = windows[ti].vis;
            let bw = windows[bi].vis;
            if (bw.top - tw.bottom).abs() <= edge_tol {
                let seam_y = (tw.bottom + bw.top) / 2;
                if (py - seam_y).abs() <= hover_tol {
                    let mut seam = ActiveSeam::empty();
                    seam.axis = SeamAxis::Horizontal;
                    seam.coord = seam_y;
                    seam.dpi = dpi;
                    let mut exp_start = if tw.left < bw.left { tw.left } else { bw.left };
                    let mut exp_end = if tw.right > bw.right { tw.right } else { bw.right };
                    let mut included = [false; MAX_GROUP_WINDOWS];
                    let limit = if n < MAX_GROUP_WINDOWS { n } else { MAX_GROUP_WINDOWS };
                    included[ti] = true;
                    included[bi] = true;

                    let mut changed = true;
                    while changed {
                        changed = false;
                        let mut k = 0;
                        while k < limit {
                            if !included[k] && windows[k].is_snappable {
                                let wb = windows[k].vis;
                                let is_top_side = (wb.bottom - seam_y).abs() <= edge_tol;
                                let is_bot_side = (wb.top - seam_y).abs() <= edge_tol;
                                if (is_top_side || is_bot_side)
                                    && interval_overlap(wb.left, wb.right, exp_start, exp_end) > 20
                                {
                                    // Z-order visibility guard (P1-NEW-05): candidate MUST be visibly topmost on its side!
                                    let sample_x = wb.center_x();
                                    let sample_y = if is_top_side { seam_y - probe } else { seam_y + probe };
                                    if top_window_at(windows, sample_x, sample_y) == Some(k) {
                                        included[k] = true;
                                        if wb.left < exp_start { exp_start = wb.left; }
                                        if wb.right > exp_end { exp_end = wb.right; }
                                        changed = true;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }

                    seam.span_start = if tw.left > bw.left { tw.left } else { bw.left };
                    seam.span_end = if tw.right < bw.right { tw.right } else { bw.right };
                    seam.min_coord = i32::MIN;
                    seam.max_coord = i32::MAX;

                    let mut k = 0;
                    while k < limit && seam.member_len < MAX_LINKED_NEIGHBORS {
                        if included[k] {
                            let wb = windows[k];
                            if (wb.vis.bottom - seam_y).abs() <= edge_tol {
                                let lo = wb.vis.top + MIN_RESIZED_HEIGHT;
                                if lo > seam.min_coord { seam.min_coord = lo; }
                                seam.members[seam.member_len] = SeamSideWindow {
                                    hwnd_raw: wb.hwnd_raw, orig_vis: wb.vis, orig_outer: wb.outer, is_before: true,
                                };
                                seam.member_len += 1;
                            } else if (wb.vis.top - seam_y).abs() <= edge_tol {
                                let hi = wb.vis.bottom - MIN_RESIZED_HEIGHT;
                                if hi < seam.max_coord { seam.max_coord = hi; }
                                seam.members[seam.member_len] = SeamSideWindow {
                                    hwnd_raw: wb.hwnd_raw, orig_vis: wb.vis, orig_outer: wb.outer, is_before: false,
                                };
                                seam.member_len += 1;
                            }
                        }
                        k += 1;
                    }
                    if seam.member_len >= 2 && seam.min_coord <= seam.max_coord {
                        seam.bar_rect = seam.compute_bar_rect(seam_y, px);
                        return Some(seam);
                    }
                }
            }
        }
    }
    None
}

/// Compute target visible rect for a seam member when the shared splitter is dragged to `new_coord`.
pub const fn compute_seam_member_rect(axis: SeamAxis, m: SeamSideWindow, new_coord: i32) -> Rect {
    match (axis, m.is_before) {
        (SeamAxis::Vertical, true) => Rect::new(m.orig_vis.left, m.orig_vis.top, new_coord, m.orig_vis.bottom),
        (SeamAxis::Vertical, false) => Rect::new(new_coord, m.orig_vis.top, m.orig_vis.right, m.orig_vis.bottom),
        (SeamAxis::Horizontal, true) => Rect::new(m.orig_vis.left, m.orig_vis.top, m.orig_vis.right, new_coord),
        (SeamAxis::Horizontal, false) => Rect::new(m.orig_vis.left, new_coord, m.orig_vis.right, m.orig_vis.bottom),
    }
}

/// BFS over flush shared edges to discover the full connected Snap Group containing `seed_idx`.
/// Ignores non-snappable occluders. Returns number of members written into `out_indices`.
pub fn find_snap_group_members(
    windows: &[WindowBox],
    seed_idx: usize,
    out_indices: &mut [usize; MAX_GROUP_WINDOWS],
) -> usize {
    if seed_idx >= windows.len() || windows.is_empty() || !windows[seed_idx].is_snappable {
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
            if !visited[j]
                && windows[j].is_snappable
                && detect_shared_edge(windows[cur].vis, windows[j].vis).is_some()
            {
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

    fn assert_strict_zero_gap_partition(work: Rect, zones: &[Rect]) {
        assert!(!zones.is_empty());
        let mut total_area = 0i64;
        for (i, z) in zones.iter().enumerate() {
            assert!(z.width() > 0 && z.height() > 0, "positive dims required");
            assert!(z.left >= work.left && z.right <= work.right && z.top >= work.top && z.bottom <= work.bottom);
            total_area += (z.width() as i64) * (z.height() as i64);
            for (j, other) in zones.iter().enumerate() {
                if i < j {
                    let ox = interval_overlap(z.left, z.right, other.left, other.right);
                    let oy = interval_overlap(z.top, z.bottom, other.top, other.bottom);
                    assert_eq!(ox * oy, 0, "zones must not overlap");
                }
            }
        }
        assert_eq!(total_area, (work.width() as i64) * (work.height() as i64));
    }

    #[test]
    fn landscape_and_portrait_strict_zero_gap_non_overlapping_partition() {
        for land in [Rect::new(0, 0, 1920, 1040), Rect::new(-1921, -13, 0, 1028)] {
            for l in LayoutKind::ALL {
                assert_strict_zero_gap_partition(land, compute_zones(land, l).as_slice());
            }
        }
        for port in [Rect::new(-1440, -1480, 0, 1040), Rect::new(0, 0, 1441, 2521)] {
            assert_eq!(Orientation::from_rect(port), Orientation::Portrait);
            for p in PortraitLayoutKind::ALL {
                assert_strict_zero_gap_partition(port, compute_portrait_zones(port, p).as_slice());
            }
        }
    }

    #[test]
    fn top_edge_drag_trigger_respects_center_strip() {
        let work = Rect::new(0, 0, 1920, 1040);
        assert!(is_top_edge_snap_trigger(960, 2, work));
        assert!(is_top_edge_snap_trigger(400, 10, work));
        assert!(!is_top_edge_snap_trigger(960, 40, work));
        assert!(!is_top_edge_snap_trigger(50, 2, work));
        assert!(!is_top_edge_snap_trigger(1900, 2, work));
    }

    #[test]
    fn shared_edge_split_resize_and_return_to_origin_restore() {
        let orig_a = Rect::new(0, 0, 960, 1040);
        let orig_b = Rect::new(960, 0, 1920, 1040);
        let mut nb = LinkedNeighbor { hwnd_raw: 2, edge: SharedEdge::Right, orig_vis: orig_b, orig_outer: orig_b, last_vis: orig_b };
        // Drag right +140px
        let step1 = compute_synced_neighbor_rect(orig_a, Rect::new(0, 0, 1100, 1040), nb).unwrap();
        assert_eq!(step1, Rect::new(1100, 0, 1920, 1040));
        nb.last_vis = step1;
        // Drag back to exact original size (or Esc cancel!) -> MUST restore B to 960..1920 (no 140px gap!)
        let step2 = compute_synced_neighbor_rect(orig_a, orig_a, nb).unwrap();
        assert_eq!(step2, orig_b);
        nb.last_vis = step2;
        // Pure window move with unmodified neighbor -> None
        assert_eq!(compute_synced_neighbor_rect(orig_a, Rect::new(100, 50, 1060, 1090), nb), None);
    }

    #[test]
    fn t_junction_three_windows_and_maximized_occluder_block_splitter() {
        // T-junction: A (left full height 0..1040), B (top-right 0..520), C (bottom-right 520..1040)
        let t_layout = [
            WindowBox { hwnd_raw: 1, vis: Rect::new(0, 0, 960, 1040), outer: Rect::new(0, 0, 960, 1040), is_snappable: true },
            WindowBox { hwnd_raw: 2, vis: Rect::new(960, 0, 1920, 520), outer: Rect::new(960, 0, 1920, 520), is_snappable: true },
            WindowBox { hwnd_raw: 3, vis: Rect::new(960, 520, 1920, 1040), outer: Rect::new(960, 520, 1920, 1040), is_snappable: true },
        ];
        // Hover between A and B at y=260 -> MUST collect ALL 3 (A, B, and C!)
        let seam = detect_seam_at_cursor(&t_layout, 960, 260, 96).expect("T-junction vertical seam");
        assert_eq!(seam.axis, SeamAxis::Vertical);
        assert_eq!(seam.member_len, 3);
        assert_eq!(compute_seam_member_rect(SeamAxis::Vertical, seam.members[0], 1100), Rect::new(0, 0, 1100, 1040));
        assert_eq!(compute_seam_member_rect(SeamAxis::Vertical, seam.members[1], 1100), Rect::new(1100, 0, 1920, 520));
        assert_eq!(compute_seam_member_rect(SeamAxis::Vertical, seam.members[2], 1100), Rect::new(1100, 520, 1920, 1040));

        // Hidden 4th window behind C sharing x=960 MUST NOT be pulled into T-junction resize (P1-NEW-05)!
        let t_with_hidden = [
            t_layout[0],
            t_layout[1],
            t_layout[2],
            WindowBox { hwnd_raw: 4, vis: Rect::new(960, 520, 1920, 1040), outer: Rect::new(960, 520, 1920, 1040), is_snappable: true },
        ];
        let seam_vis = detect_seam_at_cursor(&t_with_hidden, 960, 260, 96).expect("visible T-junction");
        assert_eq!(seam_vis.member_len, 3, "Occluded 4th window behind C MUST be excluded!");

        // Now place a Maximized Chrome occluder IN FRONT (index 0 in Z-order)!
        let occluded = [
            WindowBox { hwnd_raw: 99, vis: Rect::new(0, 0, 1920, 1040), outer: Rect::new(0, 0, 1920, 1040), is_snappable: false },
            t_layout[0],
            t_layout[1],
            t_layout[2],
        ];
        assert!(detect_seam_at_cursor(&occluded, 960, 260, 96).is_none(), "Maximized occluder MUST block background splitter!");

        // Rotated T-junction (Horizontal seam): A top full width, B bottom-left, C bottom-right
        let h_t = [
            WindowBox { hwnd_raw: 10, vis: Rect::new(0, 0, 1440, 1280), outer: Rect::new(0, 0, 1440, 1280), is_snappable: true },
            WindowBox { hwnd_raw: 11, vis: Rect::new(0, 1280, 720, 2560), outer: Rect::new(0, 1280, 720, 2560), is_snappable: true },
            WindowBox { hwnd_raw: 12, vis: Rect::new(720, 1280, 1440, 2560), outer: Rect::new(720, 1280, 1440, 2560), is_snappable: true },
        ];
        let h_seam = detect_seam_at_cursor(&h_t, 300, 1280, 120).expect("T-junction horizontal seam");
        assert_eq!(h_seam.axis, SeamAxis::Horizontal);
        assert_eq!(h_seam.member_len, 3);
        assert_eq!(h_seam.bar_rect.height(), scale_by_dpi(SPLITTER_THICKNESS, 120));
    }

    #[test]
    fn snap_group_bfs_and_strict_topology_identity_guards() {
        let w = [
            WindowBox { hwnd_raw: 1, vis: Rect::new(0, 0, 640, 1040), outer: Rect::new(0, 0, 640, 1040), is_snappable: true },
            WindowBox { hwnd_raw: 2, vis: Rect::new(640, 0, 1280, 1040), outer: Rect::new(640, 0, 1280, 1040), is_snappable: true },
            WindowBox { hwnd_raw: 3, vis: Rect::new(1280, 0, 1920, 1040), outer: Rect::new(1280, 0, 1920, 1040), is_snappable: true },
            WindowBox { hwnd_raw: 4, vis: Rect::new(200, 200, 500, 500), outer: Rect::new(200, 200, 500, 500), is_snappable: true },
        ];
        let mut group = [0usize; MAX_GROUP_WINDOWS];
        assert_eq!(find_snap_group_members(&w, 0, &mut group), 3);

        // Two DIFFERENT 2-monitor docks must NEVER cross-match by monitor_count!
        let mut office = MonitorList::empty();
        office.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1040), is_primary: true });
        office.push(MonitorEntry { work: Rect::new(-1440, -1480, 0, 1040), is_primary: false });
        office.sort_spatial();

        let mut home = MonitorList::empty();
        home.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1040), is_primary: true });
        home.push(MonitorEntry { work: Rect::new(1920, 0, 5760, 2120), is_primary: false });
        home.sort_spatial();

        let mut bank = TopologyBank::empty();
        let mut snap = WindowSnapshot::empty();
        snap.clear(2, office.topology_signature());
        let saved = SavedWindow {
            hwnd_raw: 99, pid: 4242, create_time_lo: 111, create_time_hi: 222, class_hash: 0xDEAD_BEEF,
            rect: Rect::new(-1440, 0, 0, 1040), normal_rect: Rect::new(-1440, 0, 0, 1040),
            has_normal_rect: true, is_zoomed: false, auto_minimized: true,
        };
        snap.push(saved);
        bank.upsert(&snap);

        assert!(bank.find_for_topology(office.topology_signature(), 2).is_some());
        assert!(bank.find_for_topology(home.topology_signature(), 2).is_none(), "Different 2-monitor dock MUST NOT reuse office snapshot!");

        // Recycled HWND with different PID, missing/different creation time, or different class MUST be rejected!
        assert!(saved.matches_identity(4242, 111, 222, 0xDEAD_BEEF));
        assert!(!saved.matches_identity(9999, 111, 222, 0xDEAD_BEEF));
        assert!(!saved.matches_identity(4242, 0, 0, 0xDEAD_BEEF));
        assert!(!saved.matches_identity(4242, 111, 999, 0xDEAD_BEEF));
        assert!(!saved.matches_identity(4242, 111, 222, 0xCAFE_BABE));

        // Wide CAD window spanning 50% on primary monitor stays visible when secondary unplugged!
        let mut single = MonitorList::empty();
        single.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1040), is_primary: true });
        let spanning = Rect::new(-500, 0, 500, 800); // 50% on primary -> visible!
        assert!(rect_visible_on_monitors(spanning, &single));
        let off_screen = Rect::new(-1440, 0, 0, 1040); // 0% on primary -> not visible!
        assert!(!rect_visible_on_monitors(off_screen, &single));
    }

    #[test]
    fn adjacent_monitor_clamp_preserves_internal_zero_gap() {
        let mut mons = MonitorList::empty();
        mons.push(MonitorEntry { work: Rect::new(-1440, -1480, 0, 1040), is_primary: false });
        mons.push(MonitorEntry { work: Rect::new(0, 0, 1920, 1042), is_primary: true });
        mons.sort_spatial();

        let primary_work = Rect::new(0, 0, 1920, 1042);
        let target_top = Rect::new(0, 0, 1920, 521);
        let comp = Rect::new(-8, 0, 1928, 529);
        let safe = clamp_compensated_for_adjacent_monitors(target_top, comp, primary_work, &mons);
        assert_eq!(safe, Rect::new(0, 0, 1928, 529));
    }
}
