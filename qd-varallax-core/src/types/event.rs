
use crate::{abstracts::abstract_window::VxWindowBuilder, types::{geometry::{VxSize, VxVec2}, input::{VxInputEventPhase, VxKey, VxKeyModifiers, VxMouseButton, VxMouseWheelDelta}}};


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VxMouseEvent {
	local_pos: VxVec2,
	absolute_pos: VxVec2,

	mouse_button: Option<VxMouseButton>,
	key_modifiers: VxKeyModifiers,
}
impl VxMouseEvent {
	#[inline]
	pub(crate) fn new(local_pos: VxVec2, absolute_pos: VxVec2, mouse_button: Option<VxMouseButton>, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			local_pos,
			absolute_pos,
			mouse_button,
			key_modifiers,
		}
	}

	#[inline]
	pub fn local_pos(&self) -> VxVec2 { self.local_pos }
	#[inline]
	pub fn absolute_pos(&self) -> VxVec2 { self.absolute_pos }
	#[inline]
	pub fn mouse_button(&self) -> Option<VxMouseButton> { self.mouse_button }
	#[inline]
	pub fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxKeyEvent {
	key: VxKey,
	/// 押されたならTrue, 離れたならFalse
	is_pressed: bool,
}

impl VxKeyEvent {
	#[inline]
	pub(crate) fn new(key: VxKey, is_pressed: bool) -> Self {
		Self {
			key,
			is_pressed,
		}
	}
	#[inline]
	pub fn key(&self) -> VxKey { self.key }
	#[inline]
	pub fn is_pressed(&self) -> bool { self.is_pressed }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VxWindowEvent {
	size: VxSize,
}

impl VxWindowEvent {
	#[inline]
	pub(crate) fn new(size: VxSize) -> Self {
		Self { size }
	}
	#[inline]
	pub fn size(&self) -> VxSize { self.size }
}

pub enum VxEvent {
	WindowMousePressEvent { event: VxWindowMouseEvent },
	WindowMouseReleaseEvent { event: VxWindowMouseEvent },
	WindowMouseMoveEvent { event: VxWindowMouseEvent },
	WindowMouseEnterEvent,
	WindowMouseLeaveEvent,
	WindowMouseWheelEvent { event: VxWindowMouseWheelEvent },
	//マウスイベント
	MousePressEvent { event: VxMouseEvent },
	MouseReleaseEvent { event: VxMouseEvent },
	MouseMoveEvent { event: VxMouseEvent },
	MouseWheelEvent { event: VxMouseEvent },
	//キーボードイベント
	KeyPressedEvent { event: VxKeyEvent },
	KeyReleasedEvent { event: VxKeyEvent },
	//ウィンドウイベント
	ResizeEvent { new_size: VxSize },
	ShowEvent { builder: Box<dyn VxWindowBuilder> }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VxEventResult {
	/// 処理を終了
	Accept,
	/// 処理を無視
	Ignore,
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VxWindowMouseEvent {
	occurs_pos: VxVec2,
	mouse_button: Option<VxMouseButton>,
	key_modifiers: VxKeyModifiers,
}
impl VxWindowMouseEvent {
	#[inline]
	pub(crate) fn new(occurs_pos: VxVec2, mouse_button: Option<VxMouseButton>, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			occurs_pos,
			mouse_button,
			key_modifiers
		}
	}
	#[inline]
	pub const fn pos(&self) -> VxVec2 { self.occurs_pos }
	#[inline]
	pub const fn mouse_button(&self) -> Option<VxMouseButton> { self.mouse_button }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }
}


pub struct VxWindowMouseWheelEvent {
	occurs_pos: VxVec2,
	wheel_delta: VxMouseWheelDelta,
	phase: VxInputEventPhase,
	key_modifiers: VxKeyModifiers,
}

impl VxWindowMouseWheelEvent {
	#[inline]
	pub(crate) fn new(occurs_pos: VxVec2, wheel_delta: VxMouseWheelDelta, phase: VxInputEventPhase, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			occurs_pos,
			wheel_delta,
			phase,
			key_modifiers
		}
	}
	#[inline]
	pub const fn pos(&self) -> VxVec2 { self.occurs_pos }
	#[inline]
	pub const fn wheel_delta(&self) -> VxMouseWheelDelta { self.wheel_delta }
	#[inline]
	pub const fn phase(&self) -> VxInputEventPhase { self.phase }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }
}