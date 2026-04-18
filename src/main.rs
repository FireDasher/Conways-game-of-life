use copypasta::{ClipboardContext, ClipboardProvider};
use eframe::egui::{self, pos2, vec2};
use rand::Rng;

fn main() {
	let native_options = eframe::NativeOptions::default();
	eframe::run_native("Game of Life", native_options, Box::new(|cc| Ok(Box::new(App::new(cc))))).unwrap();
}

struct App {
	width: usize,
	height: usize,
	grid: Vec<bool>,

	zoom: f32,
	pan: egui::Vec2,
	show_grid: bool,

	playing: bool, timer: f32, speed: f32,
	showing_resize_window: bool, resize_new_width: usize, resize_new_height: usize,
}

const ALPHA: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encoden(n: usize) -> String {
	if n == 0 {
		ALPHA.chars().nth(0).unwrap().to_string()
	} else {
		let mut result = String::new();
		let base = ALPHA.len();
		let mut temp = n;
		while temp > 0 {
			result.insert(0, ALPHA.chars().nth(temp % base).unwrap() as char);
			temp /= base;
		}
		result
	}
}

fn decoden(s: &str) -> usize {
	let base = ALPHA.len();
	let mut result = 0;
	for char in s.chars() {
		let idk = ALPHA.find(char).expect("Invalid code!");
		result = result * base + idk;
	}
	result
}

impl App {
	fn new(cc: &eframe::CreationContext<'_>) -> Self {
		cc.egui_ctx.set_visuals(egui::Visuals::dark());
		const SIZE: usize = 100;
		Self {
			width: SIZE, height: SIZE, grid: (0..SIZE*SIZE).map(|_| false).collect(),
			zoom: 32.0,
			pan: vec2(0.0, 0.0),
			show_grid: true,
			playing: false, timer: 0.0, speed: 50.0,
			showing_resize_window: false, resize_new_width: 100, resize_new_height: 100,
		}
	}

	fn encode(&self) -> String {
		let mut result = format!("{};{};", encoden(self.width), encoden(self.height));
		let mut count = 0;
		let mut current_value = self.grid[0];
		for &cell in &self.grid {
			if cell == current_value {
				count += 1;
			} else {
				result += &(encoden(count) + if current_value {"$"} else {"!"});
				count = 1;
				current_value = cell;
			}
		}
		result += &(encoden(count) + if current_value {"$"} else {"!"});
		result
	}
	fn decode(&mut self, code: String) {
		let parts: Vec<&str> = code.split(";").collect();
		self.width = decoden(parts[0]);
		self.height = decoden(parts[1]);

		self.grid = Vec::new();
		
		let mut chars = parts[2].chars();
		loop {
			let mut length_str = String::new();
			while let Some(c) = chars.next() {
				if c == '$' || c == '!' {
					let length = decoden(&length_str);
					let value = c == '$';
					self.grid.resize(self.grid.len() + length, value);
					break;
				}
				length_str.push(c);
			}
			if length_str.is_empty() {
				break;
			}
		}
	}

	fn step(&mut self) {
		let mut new_grid = self.grid.clone();

		for y in 0..self.height {
			for x in 0..self.width {
				let idk = x + y*self.width;
				let mut count = 0;

				// edges
				if x > 0               && self.grid[idk - 1] { count += 1 }
				if x < self.width - 1  && self.grid[idk + 1] { count += 1 }
				if y > 0               && self.grid[idk - self.width] { count += 1 }
				if y < self.height - 1 && self.grid[idk + self.width] { count += 1 }

				// corners
				if x > 0              && y > 0               && self.grid[idk - self.width - 1] { count += 1 }
				if x < self.width - 1 && y > 0               && self.grid[idk - self.width + 1] { count += 1 }
				if x > 0              && y < self.height - 1 && self.grid[idk + self.width - 1] { count += 1 }
				if x < self.width - 1 && y < self.height - 1 && self.grid[idk + self.width + 1] { count += 1 }

				new_grid[idk] = match (self.grid[idk], count) {
					(true, 2 | 3) => true,
					(false, 3) => true,
					_ => false,
				}
			}
		}

		self.grid = new_grid;
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
		egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
			ui.horizontal(|ui| {
				if ui.button(if self.playing {"⏸"} else {"▶"}).clicked() {
					self.playing = !self.playing;
				}
				if ui.button("⏹").clicked() {
					self.playing = false;
				}
				if ui.button("⏭").clicked() {
					self.step();
				}
				ui.separator();
				ui.checkbox(&mut self.show_grid, "Show grid?");
				ui.add(egui::DragValue::new(&mut self.speed).range(0.0..=1000.0).speed(1.0));
				ui.label("Speed");
				ui.separator();
				if ui.button("Save").clicked() {
					ctx.copy_text(self.encode());
				}
				if ui.button("Load").clicked() {
					self.playing = false;
					self.decode(ClipboardContext::new().unwrap().get_contents().unwrap());
				}
				ui.separator();
				if ui.button("Clear").clicked() {
					self.playing = false;
					self.grid.fill(false);
				}
				if ui.button("Random").clicked() {
					self.playing = false;
					let mut rng = rand::rng();
					self.grid = (0..self.width*self.height).map(|_| rng.random_bool(0.1)).collect();
				}
				if ui.button("Resize").clicked() {
					self.showing_resize_window = true;
					self.resize_new_width = 100;
					self.resize_new_height = 100;
				}
			});
		});
		egui::CentralPanel::default().show(ctx, |ui| {
			let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());
			let painter = ui.painter_at(rect);

			let left = rect.left() - self.pan.x;
			let right = left + self.width as f32 * self.zoom;
			let top = rect.top() - self.pan.y;
			let bottom = top + self.height as f32 * self.zoom;
			
			// grid
			for y in 0..self.height {
				for x in 0..self.width {
					if self.grid[x + y*self.width] {
						painter.rect_filled(egui::Rect::from_min_size(pos2(left + x as f32 * self.zoom, top + y as f32 * self.zoom), vec2(self.zoom, self.zoom)), 0.0, egui::Color32::WHITE);
					}
				}
			}

			// grid lines
			let line_stroke = egui::Stroke::new(1.0, egui::Color32::GRAY);
			if self.show_grid {
				for x in 0..=self.width {
					painter.line_segment([pos2(left + x as f32 * self.zoom, top), pos2(left + x as f32 * self.zoom, bottom)], line_stroke);
				}
				for y in 0..=self.height {
					painter.line_segment([pos2(left, top + y as f32 * self.zoom), pos2(right, top + y as f32 * self.zoom)], line_stroke);
				}
			} else {
				painter.line_segment([pos2(left, top), pos2(left, bottom)], line_stroke);
				painter.line_segment([pos2(right, top), pos2(right, bottom)], line_stroke);
				painter.line_segment([pos2(left, top), pos2(right, top)], line_stroke);
				painter.line_segment([pos2(left, bottom), pos2(right, bottom)], line_stroke);
			}

			let input = ui.input(|i| i.clone());

			// simulating
			if self.playing {
				self.timer += input.stable_dt * 1000.0;
				if self.timer > self.speed {
					self.step();
					self.timer = 0.0;
				}
				ctx.request_repaint();
			}

			// panning
			if response.dragged_by(egui::PointerButton::Middle) {
				self.pan -= response.drag_delta();
			}

			if input.smooth_scroll_delta.y.abs() > 0.1 {
				let pos = if let Some(pos) = input.pointer.latest_pos() {pos.to_vec2() - rect.min.to_vec2()} else {rect.size()};
				let before = (self.pan + pos) / self.zoom;
				self.zoom += (input.smooth_scroll_delta.y * 0.001) * self.zoom;
				self.pan = before * self.zoom - pos;
			}

			if self.zoom < 0.1 {
				self.zoom = 0.1;
			}

			// drawibng
			if response.dragged_by(egui::PointerButton::Primary) && let Some(pos) = input.pointer.interact_pos() && pos.x > left && pos.x < right && pos.y > top && pos.y < bottom {
				let x = ((pos.x - left) / self.zoom) as usize;
				let y = ((pos.y - top) / self.zoom) as usize;
				self.grid[x + y*self.width] = true;
			}
			if response.dragged_by(egui::PointerButton::Secondary) && let Some(pos) = input.pointer.interact_pos() && pos.x > left && pos.x < right && pos.y > top && pos.y < bottom {
				let x = ((pos.x - left) / self.zoom) as usize;
				let y = ((pos.y - top) / self.zoom) as usize;
				self.grid[x + y*self.width] = false;
			}
		});
		if self.showing_resize_window {
			egui::Window::new("Resize").show(ctx, |ui| {
				ui.horizontal(|ui| {
					ui.label("New size: ");
					ui.add(egui::DragValue::new(&mut self.resize_new_width).speed(1));
					ui.label("x");
					ui.add(egui::DragValue::new(&mut self.resize_new_height).speed(1));
				});
				ui.label("WARNING: This will clear the grid!");
				ui.horizontal(|ui| {
					if ui.button("Resize").clicked() {
						self.playing = false;
						self.width = self.resize_new_width;
						self.height = self.resize_new_height;
						self.grid = (0..self.width*self.height).map(|_| false).collect();
						self.showing_resize_window = false;
					}
					if ui.button("Cancel").clicked() {
						self.showing_resize_window = false;
					}
				});
			});
		}
	}
}