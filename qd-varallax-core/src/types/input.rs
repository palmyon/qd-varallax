use ahash::AHashMap;

use winit::event::{
	MouseScrollDelta as WinitMouseScrollDelta,
	TouchPhase as WinitTouchPhase
};

use crate::types::geometry::VxVec2;



pub type VxKey = winit::keyboard::KeyCode;
pub type VxMouseButton = winit::event::MouseButton;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct VxMouseButtonState {
	pressed: bool,
	released: bool,
	// 押されているか(押し続けている含め)どうか
	down: bool,
}

impl VxMouseButtonState {
	#[inline]
	pub(crate) const fn new(pressed: bool, released: bool, down: bool) -> Self {
		Self { pressed, released, down }
	}
	#[inline]
	pub const fn is_pressed(&self) -> bool {
		self.pressed
	}
	#[inline]
	pub const fn is_released(&self) -> bool {
		self.released
	}
	#[inline]
	pub const fn is_down(&self) -> bool {
		self.down
	}
}


pub struct VxMouseState {
	pos: VxVec2,
	delta_vec: VxVec2,
	wheel_delta: VxVec2,
	buttons: AHashMap<VxMouseButton, VxMouseButtonState>,
}

impl VxMouseState {
	#[inline]
	pub fn new(pos: VxVec2, delta_vec: VxVec2, wheel_delta: VxVec2) -> Self {
		Self { pos, delta_vec, wheel_delta, buttons: AHashMap::new() }
	}
	#[inline]
	pub const fn pos(&self) -> VxVec2 {
		self.pos
	}
	#[inline]
	pub const fn delta_vec(&self) -> VxVec2 {
		self.delta_vec
	}
	#[inline]
	pub const fn wheel_delta(&self) -> VxVec2 {
		self.wheel_delta
	}
	#[inline]
	pub const fn buttons(&self) -> &AHashMap<VxMouseButton, VxMouseButtonState> {
		&self.buttons
	}
	#[inline]
	pub const fn buttons_mut(&mut self) -> &mut AHashMap<VxMouseButton, VxMouseButtonState> {
		&mut self.buttons
	}
}


#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct VxKeyState {
	pressed: bool,
	released: bool,
	down: bool,
	// Windowsならwindowsキー、MacならCommandキー
	super_key: bool,
}

impl VxKeyState {
	#[inline]
	pub(crate) const fn new(pressed: bool, released: bool, down: bool, super_key: bool) -> Self {
		Self { pressed, released, down, super_key }
	}
	#[inline]
	pub const fn is_pressed(&self) -> bool {
		self.pressed
	}
	#[inline]
	pub const fn is_released(&self) -> bool {
		self.released
	}
	#[inline]
	pub const fn is_down(&self) -> bool {
		self.down
	}
	#[inline]
	pub const fn is_super_key(&self) -> bool {
		self.super_key
	}
}


pub struct VxKeyboardState {
	keys: AHashMap<VxKey, VxKeyState>,
}

impl VxKeyboardState {
	#[inline]
	pub fn new() -> Self {
		Self { keys: AHashMap::new() }
	}
	#[inline]
	pub const fn keys(&self) -> &AHashMap<VxKey, VxKeyState> {
		&self.keys
	}
	#[inline]
	pub const fn keys_mut(&mut self) -> &mut AHashMap<VxKey, VxKeyState> {
		&mut self.keys
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct VxKeyModifierState {
	ctrl: bool,
	shift: bool,
	alt: bool,
}

impl VxKeyModifierState {
	#[inline]
	pub(crate) const fn new(ctrl: bool, shift: bool, alt: bool) -> Self {
		Self { ctrl, shift, alt }
	}
	#[inline]
	pub const fn is_ctrl(&self) -> bool {
		self.ctrl
	}
	#[inline]
	pub const fn is_shift(&self) -> bool {
		self.shift
	}
	#[inline]
	pub const fn is_alt(&self) -> bool {
		self.alt
	}
}

pub struct VxImeState {
	enabled: bool,
	editing_string: String,
	finalize_string: String,
}
impl VxImeState {
	pub(crate) fn new() -> Self {
		Self {
			enabled: true,
			editing_string: String::new(),
			finalize_string: String::new(),
		}
	}

	#[inline]
	pub const fn is_enabled(&self) -> bool { self.enabled }
	#[inline]
	pub fn editing_string(&self) -> &String { &self.editing_string }
	#[inline]
	pub fn editing_string_mut(&mut self) -> &mut String { &mut self.editing_string }
	#[inline]
	pub fn finalize_string(&self) -> &String { &self.finalize_string }
	#[inline]
	pub fn finalize_string_mut(&mut self) -> &mut String { &mut self.finalize_string }

	#[inline]
	pub const fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
}


pub struct VxInputState {
	mouse: VxMouseState,
	key: VxKeyboardState,
	modifier: VxKeyModifierState,
	ime: VxImeState,
}

impl VxInputState {
	#[inline]
	pub(crate) fn new() -> Self {
		Self {
			mouse: VxMouseState::new(VxVec2::default(), VxVec2::default(), VxVec2::default()),
			key: VxKeyboardState::new(),
			modifier: VxKeyModifierState::new(false, false, false),
			ime: VxImeState::new(),
		}
	}
	#[inline]
	pub const fn mouse(&self) -> &VxMouseState {
		&self.mouse
	}
	#[inline]
	pub const fn mouse_mut(&mut self) -> &mut VxMouseState {
		&mut self.mouse
	}
	#[inline]
	pub const fn key(&self) -> &VxKeyboardState {
		&self.key
	}
	#[inline]
	pub const fn key_mut(&mut self) -> &mut VxKeyboardState {
		&mut self.key
	}
	#[inline]
	pub const fn modifier(&self) -> VxKeyModifierState {
		self.modifier
	}
	#[inline]
	pub const fn set_modifier_state(&mut self, modifier: VxKeyModifierState) {
		self.modifier = modifier;
	}
	#[inline]
	pub const fn ime(&self) -> &VxImeState { &self.ime }
	#[inline]
	pub const fn ime_mut(&mut self) -> &mut VxImeState { &mut self.ime }
}

bitflags::bitflags! {
	#[derive(Clone, Copy, PartialEq, Eq, Debug)]
	pub struct VxKeyModifiers: u32 {
		const NO_MODIFER     = 0;
		const ALT_MODIFIER   = 0 << 1;
		const CTRL_MODIFIER  = 0 << 2;
		const SHIFT_MODIFIER = 0 << 3;
		const META_MODIFIER  = 0 << 4;
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxInputEventPhase {
	Started,
	Moved,
	Ended,
	Cancelled,
}
impl From<WinitTouchPhase> for VxInputEventPhase {
	#[inline]
	fn from(value: WinitTouchPhase) -> Self {
		match value {
			WinitTouchPhase::Started => Self::Started,
			WinitTouchPhase::Moved => Self::Moved,
			WinitTouchPhase::Ended => Self::Ended,
			WinitTouchPhase::Cancelled => Self::Cancelled,
		}
	}
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VxMouseWheelDelta {
	LineDelta { delta: VxVec2 },
	PixelDelta { delta: VxVec2 },
}
impl From<WinitMouseScrollDelta> for VxMouseWheelDelta {
	#[inline]
	fn from(value: WinitMouseScrollDelta) -> Self {
		match value {
			WinitMouseScrollDelta::LineDelta(x, y) => Self::LineDelta { delta: VxVec2::new(x, y) },
			WinitMouseScrollDelta::PixelDelta(delta) => Self::PixelDelta { delta: VxVec2::new(delta.x as f32, delta.y as f32) },
		}
	}
}