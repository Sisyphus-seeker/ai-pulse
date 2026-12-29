use crate::state::SharedState;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Clone, Default)]
pub struct BarDockController {
    programmatic: Arc<AtomicBool>,
    move_seq: Arc<AtomicU64>,
    is_hidden: Arc<AtomicBool>,
    anchor: Arc<Mutex<Option<(i32, i32)>>>,
}

impl BarDockController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_hidden(&self) -> bool {
        self.is_hidden.load(Ordering::SeqCst)
    }

    pub fn init_anchor(&self, win: &WebviewWindow) {
        if let Ok(pos) = win.outer_position() {
            *self.anchor.lock().unwrap() = Some((pos.x, pos.y));
        }
    }

    pub fn mark_programmatic_briefly(&self) {
        self.programmatic.store(true, Ordering::SeqCst);
        let flag = self.programmatic.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(180)).await;
            flag.store(false, Ordering::SeqCst);
        });
    }

    pub fn on_bar_moved(&self, app: AppHandle, state: SharedState, pos: PhysicalPosition<i32>) {
        if self.programmatic.load(Ordering::SeqCst) || self.is_hidden.load(Ordering::SeqCst) {
            return;
        }
        *self.anchor.lock().unwrap() = Some((pos.x, pos.y));
        state.save_bar_position(pos.x, pos.y);

        let seq = self.move_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let ctrl = self.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(260)).await;
            if ctrl.move_seq.load(Ordering::SeqCst) == seq {
                ctrl.snap_if_near_edge(&app, &state);
            }
        });
    }

    pub fn snap_if_near_edge(&self, app: &AppHandle, state: &SharedState) {
        if !state.snapshot().settings.bar_edge_snap_hide {
            state.set_snapped_edge(app, "none");
            return;
        }
        let Some(win) = app.get_webview_window("bar") else {
            return;
        };
        let Ok(pos) = win.outer_position() else { return };
        let Ok(size) = win.outer_size() else { return };
        let Ok(Some(mon)) = win.current_monitor() else { return };

        let work = mon.work_area();
        let scale = mon.scale_factor();
        let thresh = (28.0 * scale) as i32;
        let wx = work.position.x;
        let wy = work.position.y;
        let ww = work.size.width as i32;
        let wh = work.size.height as i32;
        let w = size.width as i32;
        let h = size.height as i32;

        let clamped_x = pos.x.clamp(wx, (wx + ww - w).max(wx));
        let clamped_y = pos.y.clamp(wy, (wy + wh - h).max(wy));

        let (edge, target_x, target_y) = if pos.y <= wy + thresh {
            ("top", clamped_x, wy)
        } else if pos.x <= wx + thresh {
            ("left", wx, clamped_y)
        } else if pos.x + w >= wx + ww - thresh {
            ("right", (wx + ww - w).max(wx), clamped_y)
        } else {
            ("none", pos.x, pos.y)
        };

        if edge != "none" && (target_x != pos.x || target_y != pos.y) {
            self.mark_programmatic_briefly();
            let _ = win.set_position(PhysicalPosition::new(target_x, target_y));
            *self.anchor.lock().unwrap() = Some((target_x, target_y));
            state.save_bar_position(target_x, target_y);
        }
        state.set_snapped_edge(app, edge);
    }

    pub fn set_edge_hidden(&self, app: &AppHandle, state: &SharedState, hidden: bool) {
        let Some(win) = app.get_webview_window("bar") else {
            return;
        };
        let edge = state.snapped_edge();
        if hidden && (edge == "none" || !state.snapshot().settings.bar_edge_snap_hide) {
            return;
        }
        let was_hidden = self.is_hidden.swap(hidden, Ordering::SeqCst);
        if was_hidden == hidden {
            return;
        }
        let Ok(Some(mon)) = win.current_monitor() else { return };
        let work = mon.work_area();
        let scale = mon.scale_factor();
        let wx = work.position.x;
        let wy = work.position.y;
        let ww = work.size.width as i32;
        let wh = work.size.height as i32;

        let (ax, ay) = self
            .anchor
            .lock()
            .unwrap()
            .unwrap_or_else(|| {
                let p = win.outer_position().unwrap_or(PhysicalPosition::new(wx, wy));
                (p.x, p.y)
            });

        self.mark_programmatic_briefly();

        if hidden {
            match edge.as_str() {
                "top" => {
                    let nw = (156.0 * scale) as u32;
                    let nh = (10.0 * scale) as u32;
                    let full_w = (368.0 * scale) as i32;
                    let nx = (ax + (full_w - nw as i32) / 2).clamp(wx, (wx + ww - nw as i32).max(wx));
                    let _ = win.set_size(PhysicalSize::new(nw, nh));
                    let _ = win.set_position(PhysicalPosition::new(nx, wy));
                }
                "left" => {
                    let nw = (10.0 * scale) as u32;
                    let nh = (96.0 * scale) as u32;
                    let ny = ay.clamp(wy, (wy + wh - nh as i32).max(wy));
                    let _ = win.set_size(PhysicalSize::new(nw, nh));
                    let _ = win.set_position(PhysicalPosition::new(wx, ny));
                }
                "right" => {
                    let nw = (10.0 * scale) as u32;
                    let nh = (96.0 * scale) as u32;
                    let ny = ay.clamp(wy, (wy + wh - nh as i32).max(wy));
                    let _ = win.set_size(PhysicalSize::new(nw, nh));
                    let _ = win.set_position(PhysicalPosition::new((wx + ww - nw as i32).max(wx), ny));
                }
                _ => {}
            }
        } else {
            let full_w = (368.0 * scale) as u32;
            let full_h = (52.0 * scale) as u32;
            let (rx, ry) = match edge.as_str() {
                "top" => (ax.clamp(wx, (wx + ww - full_w as i32).max(wx)), wy),
                "left" => (wx, ay.clamp(wy, (wy + wh - full_h as i32).max(wy))),
                "right" => (
                    (wx + ww - full_w as i32).max(wx),
                    ay.clamp(wy, (wy + wh - full_h as i32).max(wy)),
                ),
                _ => (
                    ax.clamp(wx, (wx + ww - full_w as i32).max(wx)),
                    ay.clamp(wy, (wy + wh - full_h as i32).max(wy)),
                ),
            };
            let _ = win.set_size(PhysicalSize::new(full_w, full_h));
            let _ = win.set_position(PhysicalPosition::new(rx, ry));
        }
    }
}
