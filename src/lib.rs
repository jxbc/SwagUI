slint::include_modules!();

use slint::Global;
use slint::Model;

#[derive(Clone, Debug, Default)]
pub struct SwagStateUpdate {
    pub key: String,
    pub value: String,
    pub checked: bool,
    pub number: f32,
    pub values: Vec<String>,
}

#[derive(Debug)]
pub enum SwagStateSendError {
    EmptyKey,
    QueueFull,
    Closed,
    EventLoop(slint::EventLoopError),
}

impl std::fmt::Display for SwagStateSendError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyKey => formatter.write_str("State key is empty"),
            Self::QueueFull => formatter.write_str("State update queue is full"),
            Self::Closed => formatter.write_str("State receiver is closed"),
            Self::EventLoop(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for SwagStateSendError {}

#[derive(Default)]
struct StateUpdateQueue {
    updates: std::sync::Mutex<(std::collections::HashMap<String, SwagStateUpdate>, usize)>,
    pending: std::sync::atomic::AtomicBool,
    closed: std::sync::atomic::AtomicBool,
}

struct StateDispatchGuard {
    queue: std::sync::Arc<StateUpdateQueue>,
    completed: bool,
}

impl Drop for StateDispatchGuard {
    fn drop(&mut self) {
        if !self.completed {
            self.queue
                .closed
                .store(true, std::sync::atomic::Ordering::Release);
            let mut pending = self
                .queue
                .updates
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            pending.0.clear();
            pending.1 = 0;
        }
    }
}

#[derive(Clone)]
pub struct SwagStateSender {
    queue: std::sync::Arc<StateUpdateQueue>,
    dispatch: std::sync::Arc<
        dyn Fn(StateDispatchGuard) -> Result<(), slint::EventLoopError> + Send + Sync,
    >,
}

impl SwagStateUpdate {
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.key.capacity()
            + self.value.capacity()
            + self.values.capacity() * std::mem::size_of::<String>()
            + self.values.iter().map(String::capacity).sum::<usize>()
    }
}

impl SwagStateSender {
    pub fn send(&self, mut update: SwagStateUpdate) -> Result<(), SwagStateSendError> {
        use std::sync::atomic::Ordering;
        if update.key.is_empty() {
            return Err(SwagStateSendError::EmptyKey);
        }
        let mut pending = self
            .queue
            .updates
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if self.queue.closed.load(Ordering::Acquire) {
            return Err(SwagStateSendError::Closed);
        }
        let previous = pending
            .0
            .get_key_value(&update.key)
            .map(|(key, value)| (key.capacity() + value.bytes(), key.capacity()));
        let old = previous.map_or(0, |entry| entry.0);
        let bytes = update.bytes() - update.key.capacity()
            + previous.map_or(update.key.capacity(), |entry| entry.1);
        if (pending.0.len() >= 4096 && !pending.0.contains_key(&update.key))
            || pending.1.saturating_sub(old).saturating_add(bytes) > 4 * 1024 * 1024
        {
            return Err(SwagStateSendError::QueueFull);
        }
        pending.1 = pending.1 - old + bytes;
        let key = std::mem::take(&mut update.key);
        pending.0.insert(key, update);
        let dispatch = !self.queue.pending.swap(true, Ordering::AcqRel);
        drop(pending);
        if dispatch {
            (self.dispatch)(StateDispatchGuard {
                queue: self.queue.clone(),
                completed: false,
            })
            .map_err(SwagStateSendError::EventLoop)?;
        }
        Ok(())
    }
}

pub fn state_sender<C>(window: &C) -> SwagStateSender
where
    C: slint::ComponentHandle + 'static,
    for<'a> SwagState<'a>: slint::Global<'a, C>,
{
    let weak = window.as_weak();
    SwagStateSender {
        queue: Default::default(),
        dispatch: std::sync::Arc::new(move |guard| {
            weak.upgrade_in_event_loop(move |window| {
                let weak = window.as_weak();
                slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
                    let mut guard = guard;
                    let Some(window) = weak.upgrade() else {
                        return;
                    };
                    let updates = {
                        let mut pending = guard
                            .queue
                            .updates
                            .lock()
                            .unwrap_or_else(|error| error.into_inner());
                        let updates = std::mem::take(&mut pending.0);
                        pending.1 = 0;
                        guard
                            .queue
                            .pending
                            .store(false, std::sync::atomic::Ordering::Release);
                        updates
                    };
                    let state = window.global::<SwagState>();
                    for (key, update) in updates {
                        let key: slint::SharedString = key.into();
                        let mut value = state.invoke_get(key.clone());
                        value.value = update.value.into();
                        value.checked = update.checked;
                        value.number = update.number;
                        value.values =
                            widget_model(update.values.into_iter().map(Into::into).collect());
                        state.invoke_set(key, value);
                    }
                    guard.completed = true;
                });
            })
        }),
    }
}

fn initialize_globals<F>(globals: &std::rc::Rc<swaguiSharedGlobals>, window: F)
where
    F: Fn() -> Option<std::rc::Rc<dyn slint::platform::WindowAdapter>> + 'static,
{
    let window: WindowGetter = std::rc::Rc::new(window);
    initialize_widgets(
        &WidgetLogic(globals.global_WidgetLogic.clone(), Default::default()),
        window.clone(),
    );
    initialize_input(&InputLogic(
        globals.global_InputLogic.clone(),
        Default::default(),
    ));
    initialize_code(&CodeLogic(
        globals.global_CodeLogic.clone(),
        Default::default(),
    ));
    initialize_events(
        &EventLogic(globals.global_EventLogic.clone(), Default::default()),
        window.clone(),
    );
    initialize_forms(
        &FormLogic(globals.global_FormLogic.clone(), Default::default()),
        window.clone(),
    );
    initialize_state(&SwagState(
        globals.global_SwagState.clone(),
        Default::default(),
    ));
    #[cfg(feature = "files")]
    initialize_files(
        &FileLogic(globals.global_FileLogic.clone(), Default::default()),
        window,
    );
}

#[derive(Default)]
struct EventMessage {
    kind: SwagEventKind,
    pointer: SwagPointer,
    selection: SwagSelection,
    key: i_slint_core::items::KeyEvent,
    value: slint::SharedString,
    source: slint::SharedString,
    state: bool,
}

#[derive(Default)]
struct PointerState {
    hover: bool,
    pressed: bool,
    start: slint::LogicalPosition,
    start_local: slint::LogicalPosition,
    last: slint::LogicalPosition,
    click: Option<(
        i_slint_core::animations::Instant,
        slint::LogicalPosition,
        u8,
    )>,
    moved: bool,
}

struct EventSubscription {
    marker: i_slint_core::item_tree::ItemWeak,
    root: i_slint_core::item_tree::ItemWeak,
    options: SwagEventOptions,
    emit: std::rc::Rc<dyn Fn(EventMessage)>,
    pointer: std::cell::RefCell<PointerState>,
    trackers: std::cell::RefCell<Vec<i_slint_core::properties::ChangeTracker>>,
    lazy_fired: std::pin::Pin<Box<i_slint_core::Property<bool>>>,
    screen_state: std::cell::Cell<Option<bool>>,
    lazy_state: std::cell::Cell<Option<bool>>,
    lazy_delivered: std::cell::Cell<Option<bool>>,
    lazy_sample: std::cell::Cell<Option<(f32, i_slint_core::animations::Instant, f32)>>,
    lazy_runtime: std::rc::Rc<LazyRuntime>,
}

struct LazyRuntime {
    window: WindowGetter,
    epoch: std::pin::Pin<Box<i_slint_core::Property<u64>>>,
    idle: slint::Timer,
    last_motion: std::cell::Cell<i_slint_core::animations::Instant>,
    preparation: slint::Timer,
    queue: std::cell::RefCell<Vec<(std::rc::Weak<EventSubscription>, f32)>>,
    last_batch: std::cell::Cell<i_slint_core::animations::Instant>,
    batch_used: std::cell::Cell<usize>,
}

impl LazyRuntime {
    fn now(&self) -> i_slint_core::animations::Instant {
        (self.window)()
            .map(|adapter| {
                i_slint_core::animations::Instant::now(
                    i_slint_core::window::WindowInner::from_pub(adapter.window()).context(),
                )
            })
            .unwrap_or_default()
    }

    fn motion(self: &std::rc::Rc<Self>) {
        self.last_motion.set(self.now());
        if !self.idle.running() {
            self.schedule_idle(std::time::Duration::from_millis(120));
        }
    }

    fn schedule_idle(self: &std::rc::Rc<Self>, delay: std::time::Duration) {
        let weak = std::rc::Rc::downgrade(self);
        self.idle
            .start(slint::TimerMode::SingleShot, delay, move || {
                let Some(runtime) = weak.upgrade() else {
                    return;
                };

                let elapsed = runtime.now() - runtime.last_motion.get();
                let duration = std::time::Duration::from_millis(120);
                if elapsed < duration {
                    runtime.schedule_idle(duration - elapsed);
                } else {
                    runtime
                        .epoch
                        .as_ref()
                        .set(runtime.epoch.as_ref().get_untracked().wrapping_add(1));
                }
            });
    }

    fn enqueue(self: &std::rc::Rc<Self>, subscription: &std::rc::Rc<EventSubscription>) {
        let Some(marker) = subscription.marker.upgrade() else {
            return;
        };
        let bounds = event_bounds(&marker);
        let viewport = event_viewport(&marker);
        let distance = (bounds.min_y() - viewport.max_y())
            .max(viewport.min_y() - bounds.max_y())
            .max(0.0);
        let weak = std::rc::Rc::downgrade(subscription);
        {
            let mut queue = self.queue.borrow_mut();
            queue.retain(|(entry, _)| entry.strong_count() > 0);
            if !queue
                .iter()
                .any(|(entry, _)| std::rc::Weak::ptr_eq(entry, &weak))
            {
                queue.push((weak, distance));
            }
        }
        if !self.preparation.running() {
            self.prepare(std::time::Duration::ZERO);
        }
    }

    fn prepare(self: &std::rc::Rc<Self>, delay: std::time::Duration) {
        let weak = std::rc::Rc::downgrade(self);
        self.preparation
            .start(slint::TimerMode::SingleShot, delay, move || {
                let Some(runtime) = weak.upgrade() else {
                    return;
                };
                let now = runtime.now();
                if now - runtime.last_batch.get() >= std::time::Duration::from_millis(16) {
                    runtime.last_batch.set(now);
                    runtime.batch_used.set(0);
                }
                runtime
                    .queue
                    .borrow_mut()
                    .sort_by(|a, b| b.1.total_cmp(&a.1));
                let start = std::time::Instant::now();
                while runtime.batch_used.get() < 2
                    && start.elapsed() < std::time::Duration::from_millis(2)
                {
                    let next = runtime.queue.borrow_mut().pop();
                    let Some((weak, _)) = next else {
                        break;
                    };
                    if let Some(subscription) = weak.upgrade()
                        && subscription.lazy_state.get() == Some(true)
                        && subscription.lazy_delivered.get() != Some(true)
                        && subscription.marker.upgrade().is_some()
                    {
                        subscription.deliver_lazy(true);
                        runtime.batch_used.set(runtime.batch_used.get() + 1);
                    }
                }
                if !runtime.queue.borrow().is_empty() {
                    runtime.prepare(std::time::Duration::from_millis(16));
                }
            });
    }
}

type EventHookChain =
    std::rc::Rc<std::cell::RefCell<Option<i_slint_core::context::WindowEventHook>>>;

thread_local! {
    static EVENT_SUBSCRIPTIONS: std::cell::RefCell<std::rc::Rc<Vec<std::rc::Weak<EventSubscription>>>> = Default::default();
    static EVENT_MODIFIERS: std::cell::Cell<[bool; 8]> = const { std::cell::Cell::new([false; 8]) };
    static EVENT_HOOK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EVENT_HOOK_CHAIN: std::cell::RefCell<Option<EventHookChain>> = const { std::cell::RefCell::new(None) };
}

fn update_event_modifiers(event: &slint::platform::WindowEvent) {
    use slint::platform::{Key, WindowEvent};
    let (text, pressed) = match event {
        WindowEvent::KeyPressed { text } => (text, true),
        WindowEvent::KeyReleased { text } => (text, false),
        WindowEvent::WindowActiveChanged(false) => {
            EVENT_MODIFIERS.with(|state| state.set([false; 8]));
            return;
        }
        _ => return,
    };
    let keys = [
        Key::Shift,
        Key::ShiftR,
        Key::Control,
        Key::ControlR,
        Key::Alt,
        Key::AltGr,
        Key::Meta,
        Key::MetaR,
    ];
    if let Some(index) = text
        .chars()
        .next()
        .and_then(|text| keys.iter().position(|key| char::from(*key) == text))
    {
        EVENT_MODIFIERS.with(|state| {
            let mut keys = state.get();
            keys[index] = pressed;
            state.set(keys);
        });
    }
}

fn event_modifiers() -> i_slint_core::items::KeyboardModifiers {
    EVENT_MODIFIERS.with(|state| {
        let keys = state.get();
        let mut modifiers = i_slint_core::items::KeyboardModifiers::default();
        modifiers.shift = keys[0] || keys[1];
        modifiers.alt = keys[4] || keys[5];
        modifiers.control = if cfg!(target_os = "macos") {
            keys[6] || keys[7]
        } else {
            keys[2] || keys[3]
        };
        modifiers.meta = if cfg!(target_os = "macos") {
            keys[2] || keys[3]
        } else {
            keys[6] || keys[7]
        };
        modifiers
    })
}

fn event_contains(
    root: &i_slint_core::item_tree::ItemRc,
    item: &i_slint_core::item_tree::ItemRc,
) -> bool {
    use i_slint_core::item_tree::ParentItemTraversalMode;
    let mut current = Some(item.clone());
    while let Some(item) = current {
        if item == *root {
            return true;
        }
        current = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    }
    false
}

fn event_bounds(item: &i_slint_core::item_tree::ItemRc) -> i_slint_core::lengths::LogicalRect {
    let geometry = item.geometry();
    let Some(tree) = item.window_adapter().and_then(|adapter| {
        i_slint_core::window::WindowInner::from_pub(adapter.window()).try_component()
    }) else {
        return geometry;
    };
    item.transform_to_item_tree(&tree)
        .outer_transformed_rect(&geometry.cast())
        .cast()
}

fn event_viewport(item: &i_slint_core::item_tree::ItemRc) -> i_slint_core::lengths::LogicalRect {
    use i_slint_core::item_tree::ParentItemTraversalMode;
    let Some(adapter) = item.window_adapter() else {
        return Default::default();
    };
    let size = adapter
        .window()
        .size()
        .to_logical(adapter.window().scale_factor());
    let mut viewport = i_slint_core::lengths::LogicalRect::from_size(
        i_slint_core::lengths::LogicalSize::new(size.width, size.height),
    );
    let mut parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    while let Some(ancestor) = parent {
        if ancestor.borrow().as_ref().clips_children() {
            viewport = viewport
                .intersection(&event_bounds(&ancestor))
                .unwrap_or_default();
        }
        parent = ancestor.parent_item(ParentItemTraversalMode::StopAtPopups);
    }
    viewport
}

fn selection_data(
    value: slint::SharedString,
    anchor: i32,
    cursor: i32,
    source: slint::SharedString,
    bounds: i_slint_core::lengths::LogicalRect,
    origin: i_slint_core::lengths::LogicalPoint,
) -> SwagSelection {
    let boundary = |offset: i32| {
        let mut offset = (offset.max(0) as usize).min(value.len());
        while !value.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    };
    let anchor = boundary(anchor);
    let cursor = boundary(cursor);
    let start = anchor.min(cursor);
    let end = anchor.max(cursor);
    SwagSelection {
        text: value[start..end].into(),
        start: start as i32,
        end: end as i32,
        anchor: anchor as i32,
        cursor: cursor as i32,
        start_character: value[..start].chars().count() as i32,
        end_character: value[..end].chars().count() as i32,
        reversed: cursor < anchor,
        x: bounds.origin.x - origin.x,
        y: bounds.origin.y - origin.y,
        window_x: bounds.origin.x,
        window_y: bounds.origin.y,
        width: bounds.size.width,
        height: bounds.size.height,
        value,
        source,
        ..Default::default()
    }
}

impl EventSubscription {
    fn deliver_lazy(&self, state: bool) {
        if state {
            self.lazy_fired.as_ref().set(true);
        }
        if self.lazy_delivered.replace(Some(state)) == Some(state) {
            return;
        }
        self.send(EventMessage {
            kind: SwagEventKind::Lazy,
            state,
            ..Default::default()
        });
    }

    fn send(&self, message: EventMessage) {
        if self.marker.upgrade().is_some() {
            (self.emit)(message);
        }
    }

    fn observe(self: &std::rc::Rc<Self>) {
        use i_slint_core::accessibility::AccessibleStringProperty;
        use i_slint_core::items::{FocusScope, TextInput};
        use i_slint_core::properties::ChangeTracker;
        let Some(root) = self.root.upgrade() else {
            return;
        };
        if self.options.screen || self.options.lazy {
            let tracker = ChangeTracker::default();
            let weak = std::rc::Rc::downgrade(self);
            tracker.init_delayed(
                weak,
                |weak| {
                    let subscription = weak.upgrade()?;
                    if !subscription.options.screen
                        && subscription.options.lazy_once
                        && subscription.lazy_fired.as_ref().get()
                    {
                        return None;
                    }
                    let marker = subscription.marker.upgrade()?;
                    let bounds = event_bounds(&marker);
                    let viewport = event_viewport(&marker);
                    let margin = subscription.options.lazy_margin.max(0.0)
                        + viewport.height() * subscription.options.lazy_percent.max(0.0) / 100.0;
                    let mut before = margin;
                    let mut after = margin;
                    if subscription.options.lazy_adaptive {
                        let runtime = &subscription.lazy_runtime;
                        let _ = runtime.epoch.as_ref().get();
                        let now = runtime.now();
                        let y = bounds.origin.y;
                        let mut velocity = 0.0;
                        if let Some((previous, time, speed)) = subscription.lazy_sample.get() {
                            let elapsed = (now - time).as_secs_f32() * 1000.0;
                            if (y - previous).abs() > 0.5 {
                                velocity = if elapsed <= 200.0 {
                                    speed * 0.25 + (previous - y) / elapsed.max(1.0) * 0.75
                                } else {
                                    0.0
                                };
                                subscription.lazy_sample.set(Some((y, now, velocity)));
                                runtime.motion();
                            } else if elapsed < 120.0 {
                                velocity = speed;
                            } else {
                                subscription.lazy_sample.set(Some((y, now, 0.0)));
                            }
                        } else {
                            subscription.lazy_sample.set(Some((y, now, 0.0)));
                        }
                        let lead = (velocity.abs() * 80.0).min(600.0);
                        if velocity > 0.0 {
                            after += lead;
                        } else {
                            before += lead;
                        }
                    }
                    let lazy_viewport = i_slint_core::lengths::LogicalRect::new(
                        viewport.origin - i_slint_core::lengths::LogicalVector::new(0.0, before),
                        viewport.size
                            + i_slint_core::lengths::LogicalSize::new(0.0, before + after),
                    );
                    Some((
                        bounds.intersects(&viewport),
                        !viewport.is_empty() && bounds.intersects(&lazy_viewport),
                    ))
                },
                |weak, states| {
                    let (Some(subscription), Some((screen, lazy))) = (weak.upgrade(), states)
                    else {
                        return;
                    };
                    if subscription.options.screen
                        && subscription.screen_state.replace(Some(*screen)) != Some(*screen)
                    {
                        subscription.send(EventMessage {
                            kind: SwagEventKind::Screen,
                            state: *screen,
                            ..Default::default()
                        });
                    }
                    if subscription.options.lazy
                        && (!subscription.options.lazy_once
                            || !subscription.lazy_fired.as_ref().get())
                    {
                        let changed = subscription.lazy_state.replace(Some(*lazy)) != Some(*lazy);
                        if changed
                            || (*screen && *lazy && subscription.lazy_delivered.get() != Some(true))
                        {
                            if *lazy
                                && !*screen
                                && subscription.options.lazy_adaptive
                                && subscription.lazy_delivered.get() != Some(true)
                            {
                                subscription.lazy_runtime.enqueue(&subscription);
                            } else {
                                subscription.deliver_lazy(*lazy);
                            }
                        }
                    }
                },
            );
            self.trackers.borrow_mut().push(tracker);
        }
        if self.options.change || self.options.selection {
            root.visit_descendants::<()>(|item| {
                if item.downcast::<TextInput>().is_none() {
                    return std::ops::ControlFlow::Continue(());
                }
                let source = item
                    .accessible_string_property(AccessibleStringProperty::Id)
                    .filter(|id| !id.is_empty())
                    .or_else(|| item.accessible_string_property(AccessibleStringProperty::Label))
                    .unwrap_or_default();
                if self.options.change {
                    let tracker = ChangeTracker::default();
                    tracker.init(
                        (
                            std::rc::Rc::downgrade(self),
                            item.downgrade(),
                            source.clone(),
                        ),
                        |(_, item, _)| {
                            let item = item.upgrade()?;
                            Some(item.downcast::<TextInput>()?.as_pin_ref().text())
                        },
                        |(subscription, _, source), value| {
                            if let (Some(subscription), Some(value)) =
                                (subscription.upgrade(), value)
                            {
                                subscription.send(EventMessage {
                                    kind: SwagEventKind::Change,
                                    value: value.clone(),
                                    source: source.clone(),
                                    ..Default::default()
                                });
                            }
                        },
                    );
                    self.trackers.borrow_mut().push(tracker);
                }
                if self.options.selection {
                    let tracker = ChangeTracker::default();
                    tracker.init(
                        (std::rc::Rc::downgrade(self), item.downgrade(), source),
                        |(subscription, item, _)| {
                            let item = item.upgrade()?;
                            let input = item.downcast::<TextInput>()?;
                            let input = input.as_pin_ref();
                            let marker = subscription.upgrade()?.marker.upgrade()?;
                            Some((
                                input.text(),
                                input.anchor_position_byte_offset(),
                                input.cursor_position_byte_offset(),
                                event_bounds(&item),
                                marker.map_to_window(Default::default()),
                            ))
                        },
                        |(subscription, item, source), selection| {
                            let (
                                Some(subscription),
                                Some(item),
                                Some((value, anchor, cursor, bounds, origin)),
                            ) = (subscription.upgrade(), item.upgrade(), selection)
                            else {
                                return;
                            };
                            let mut selection = selection_data(
                                value.clone(),
                                *anchor,
                                *cursor,
                                source.clone(),
                                *bounds,
                                *origin,
                            );
                            if let (Some(adapter), Some(input)) =
                                (item.window_adapter(), item.downcast::<TextInput>())
                            {
                                let input = input.as_pin_ref();
                                let renderer = adapter.renderer();
                                let caret = renderer.text_input_cursor_rect_for_byte_offset(
                                    input,
                                    &item,
                                    selection.cursor as usize,
                                    input.cursor_position_affinity(),
                                );
                                let anchor = renderer.text_input_cursor_rect_for_byte_offset(
                                    input,
                                    &item,
                                    selection.anchor as usize,
                                    input.cursor_position_affinity(),
                                );
                                let cursor_window = item.map_to_window(
                                    item.geometry().origin + caret.origin.to_vector(),
                                );
                                let anchor_window = item.map_to_window(
                                    item.geometry().origin + anchor.origin.to_vector(),
                                );
                                selection.cursor_x = cursor_window.x - origin.x;
                                selection.cursor_y = cursor_window.y - origin.y;
                                selection.anchor_x = anchor_window.x - origin.x;
                                selection.anchor_y = anchor_window.y - origin.y;
                                selection.window_cursor_x = cursor_window.x;
                                selection.window_cursor_y = cursor_window.y;
                                selection.cursor_height = caret.height();
                            }
                            subscription.send(EventMessage {
                                kind: SwagEventKind::Selection,
                                selection,
                                ..Default::default()
                            });
                        },
                    );
                    self.trackers.borrow_mut().push(tracker);
                }
                std::ops::ControlFlow::Continue(())
            });
        }
        if self.options.focus {
            let tracker = ChangeTracker::default();
            tracker.init_delayed(
                (std::rc::Rc::downgrade(self), self.root.clone()),
                |(_, root)| {
                    let Some(root) = root.upgrade() else {
                        return false;
                    };
                    let mut focused = false;
                    root.visit_descendants::<()>(|item| {
                        focused |= item
                            .downcast::<TextInput>()
                            .is_some_and(|input| input.as_pin_ref().has_focus())
                            || item
                                .downcast::<FocusScope>()
                                .is_some_and(|scope| scope.as_pin_ref().has_focus());
                        if focused {
                            std::ops::ControlFlow::Break(())
                        } else {
                            std::ops::ControlFlow::Continue(())
                        }
                    });
                    focused
                },
                |(subscription, _), state| {
                    if let Some(subscription) = subscription.upgrade() {
                        subscription.send(EventMessage {
                            kind: SwagEventKind::Focus,
                            state: *state,
                            ..Default::default()
                        });
                    }
                },
            );
            self.trackers.borrow_mut().push(tracker);
        }
    }

    fn handle(
        &self,
        adapter: &std::rc::Rc<dyn slint::platform::WindowAdapter>,
        event: &slint::platform::WindowEvent,
    ) {
        use slint::platform::{PointerEventButton, WindowEvent};
        let (Some(marker), Some(root)) = (self.marker.upgrade(), self.root.upgrade()) else {
            return;
        };
        if !marker
            .window_adapter()
            .is_some_and(|window| std::rc::Rc::ptr_eq(&window, adapter))
        {
            return;
        }
        let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
        if self.options.keys {
            if let WindowEvent::KeyPressed { text } | WindowEvent::KeyPressRepeated { text } = event
            {
                let focused = window
                    .focus_item
                    .borrow()
                    .upgrade()
                    .is_some_and(|item| event_contains(&root, &item));
                if focused || self.options.global_keys {
                    let mut key = i_slint_core::items::KeyEvent::default();
                    key.text = text.clone();
                    key.modifiers = event_modifiers();
                    key.repeat = matches!(event, WindowEvent::KeyPressRepeated { .. });
                    self.send(EventMessage {
                        kind: SwagEventKind::Key,
                        key,
                        ..Default::default()
                    });
                }
            }
        }
        if !(self.options.pointer
            || self.options.clicks
            || self.options.moving
            || self.options.tracking)
        {
            return;
        }
        let bounds = event_bounds(&marker);
        let position = match event {
            WindowEvent::PointerPressed { position, .. }
            | WindowEvent::PointerReleased { position, .. }
            | WindowEvent::PointerMoved { position } => *position,
            WindowEvent::PointerExited
            | WindowEvent::WindowActiveChanged(false)
            | WindowEvent::CloseRequested => self.pointer.borrow().last,
            _ => return,
        };
        let point = i_slint_core::lengths::LogicalPoint::new(position.x, position.y);
        let geometry = marker.geometry();
        let local = window
            .try_component()
            .and_then(|tree| marker.transform_to_item_tree(&tree).inverse())
            .map(|transform| {
                transform.transform_point(point.cast()).cast() - geometry.origin.to_vector()
            })
            .unwrap_or_else(|| {
                i_slint_core::lengths::LogicalPoint::new(
                    position.x - bounds.origin.x,
                    position.y - bounds.origin.y,
                )
            });
        let routed = root
            .downcast::<i_slint_core::items::TouchArea>()
            .is_some_and(|area| area.as_pin_ref().has_hover());
        let inside = routed
            && i_slint_core::lengths::LogicalRect::from_size(geometry.size).contains(local)
            && event_viewport(&marker).contains(point)
            && !matches!(
                event,
                WindowEvent::PointerExited
                    | WindowEvent::WindowActiveChanged(false)
                    | WindowEvent::CloseRequested
            );
        let mut messages: [Option<EventMessage>; 5] = Default::default();
        let mut count = 0;
        let mut push = |message| {
            messages[count] = Some(message);
            count += 1;
        };
        let mut state = self.pointer.borrow_mut();
        let was_pressed = state.pressed;
        let hover_changed = inside != state.hover;
        state.last = position;
        if inside != state.hover {
            state.hover = inside;
            push(EventMessage {
                kind: SwagEventKind::Hover,
                state: inside,
                ..Default::default()
            });
        }
        let mut button = PointerEventButton::Other;
        let mut phase = SwagEventKind::Pointer;
        match event {
            WindowEvent::PointerPressed {
                button: pressed_button,
                ..
            } if inside && *pressed_button == PointerEventButton::Left => {
                state.pressed = true;
                state.start = position;
                state.start_local = slint::LogicalPosition::new(local.x, local.y);
                state.moved = false;
                button = *pressed_button;
                if self.options.tracking {
                    phase = SwagEventKind::Start;
                }
            }
            WindowEvent::PointerMoved { .. } => {
                if state.pressed
                    && (position.x - state.start.x).hypot(position.y - state.start.y)
                        > self.options.click_distance.max(0.0)
                {
                    state.moved = true;
                }
                if state.pressed && self.options.tracking {
                    phase = SwagEventKind::Tracking;
                } else if inside && self.options.moving {
                    phase = SwagEventKind::Move;
                }
            }
            WindowEvent::PointerReleased {
                button: released_button,
                ..
            } if *released_button == PointerEventButton::Left && state.pressed => {
                state.pressed = false;
                button = *released_button;
                if self.options.tracking {
                    phase = SwagEventKind::End;
                }
            }
            WindowEvent::PointerExited
            | WindowEvent::WindowActiveChanged(false)
            | WindowEvent::CloseRequested => {
                if state.pressed && self.options.tracking {
                    phase = SwagEventKind::Cancel;
                }
                state.pressed = false;
                state.click = None;
            }
            _ => {}
        }
        let pointer = SwagPointer {
            x: local.x,
            y: local.y,
            window_x: position.x,
            window_y: position.y,
            start_x: state.start_local.x,
            start_y: state.start_local.y,
            delta_x: position.x - state.start.x,
            delta_y: position.y - state.start.y,
            progress_x: (local.x / geometry.width().max(1.0)).clamp(0.0, 1.0),
            progress_y: (local.y / geometry.height().max(1.0)).clamp(0.0, 1.0),
            pressed: state.pressed,
            button,
            modifiers: event_modifiers(),
        };
        if matches!(
            event,
            WindowEvent::PointerReleased {
                button: PointerEventButton::Left,
                ..
            }
        ) && inside
            && was_pressed
        {
            let distance = self.options.click_distance.max(0.0);
            let near = |left: slint::LogicalPosition, right: slint::LogicalPosition| {
                (left.x - right.x).hypot(left.y - right.y) <= distance
            };
            if self.options.clicks && !state.moved && near(position, state.start) {
                let now = i_slint_core::animations::Instant::now(window.context());
                let clicks = state
                    .click
                    .filter(|(time, point, _)| {
                        now.duration_since(*time).as_millis()
                            <= self.options.click_interval.max(0) as u128
                            && near(position, *point)
                    })
                    .map_or(1, |(_, _, count)| count % 3 + 1);
                state.click = Some((now, position, clicks));
                push(EventMessage {
                    kind: SwagEventKind::Click,
                    pointer: pointer.clone(),
                    ..Default::default()
                });
                if clicks == 2 || clicks == 3 {
                    push(EventMessage {
                        kind: if clicks == 2 {
                            SwagEventKind::Double
                        } else {
                            SwagEventKind::Triple
                        },
                        pointer: pointer.clone(),
                        ..Default::default()
                    });
                }
            } else {
                state.click = None;
            }
        }
        if inside || phase != SwagEventKind::Pointer || was_pressed || hover_changed {
            push(EventMessage {
                kind: phase,
                pointer,
                ..Default::default()
            });
        }
        drop(state);
        for message in messages.into_iter().flatten() {
            self.send(message);
        }
    }
}

fn clear_unused_event_hook() {
    let live = EVENT_SUBSCRIPTIONS.with(|subscriptions| {
        subscriptions.borrow().iter().any(|entry| {
            entry
                .upgrade()
                .is_some_and(|entry| entry.marker.upgrade().is_some())
        })
    });
    if !live && EVENT_HOOK.with(|installed| installed.get()) {
        EVENT_HOOK_CHAIN.with(|chain| {
            if let Some(chain) = chain.borrow_mut().take() {
                let _ = i_slint_core::context::set_window_event_hook(chain.borrow_mut().take());
            }
        });
        EVENT_HOOK.with(|installed| installed.set(false));
        EVENT_MODIFIERS.with(|state| state.set([false; 8]));
        EVENT_SUBSCRIPTIONS.with(|subscriptions| *subscriptions.borrow_mut() = Default::default());
    }
}

fn event_options_enabled(options: &SwagEventOptions) -> bool {
    options.pointer
        || options.clicks
        || options.moving
        || options.tracking
        || options.keys
        || options.change
        || options.selection
        || options.screen
        || options.lazy
        || options.focus
}

fn find_event_marker(window: &WindowGetter, id: i32) -> Option<i_slint_core::item_tree::ItemRc> {
    use i_slint_core::accessibility::AccessibleStringProperty;
    use i_slint_core::item_tree::ItemRc;
    let adapter = window()?;
    let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
    let tree = window.try_component()?;
    let expected = format!("swag-events-{id}");
    for tree in std::iter::once(tree).chain(
        window
            .active_popups()
            .iter()
            .map(|popup| popup.component.clone()),
    ) {
        let found = ItemRc::new_root(tree).visit_descendants(|item| {
            if item
                .accessible_string_property(AccessibleStringProperty::Id)
                .is_some_and(|value| value == expected)
            {
                std::ops::ControlFlow::Break(item.clone())
            } else {
                std::ops::ControlFlow::Continue(())
            }
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

fn register_event_hook(subscription: &std::rc::Rc<EventSubscription>) {
    EVENT_SUBSCRIPTIONS.with(|subscriptions| {
        let mut subscriptions = subscriptions.borrow_mut();
        let entries = std::rc::Rc::make_mut(&mut subscriptions);
        entries.retain(|entry| entry.strong_count() > 0);
        entries.push(std::rc::Rc::downgrade(subscription));
    });
    if EVENT_HOOK.with(|installed| installed.replace(true)) {
        return;
    }
    let previous = std::rc::Rc::new(std::cell::RefCell::new(
        None::<i_slint_core::context::WindowEventHook>,
    ));
    let chain = previous.clone();
    let result = i_slint_core::context::set_window_event_hook(Some(Box::new(
        move |adapter, event, result| {
            update_event_modifiers(event);
            let subscriptions =
                EVENT_SUBSCRIPTIONS.with(|subscriptions| subscriptions.borrow().clone());
            let mut live = false;
            for subscription in subscriptions.iter().filter_map(std::rc::Weak::upgrade) {
                if subscription.marker.upgrade().is_some() {
                    live = true;
                    subscription.handle(adapter, event);
                }
            }
            if let Some(previous) = chain.borrow().as_ref() {
                previous(adapter, event, result);
            }
            if !live {
                slint::Timer::single_shot(std::time::Duration::ZERO, clear_unused_event_hook);
            }
        },
    )));
    match result {
        Ok(hook) => {
            previous.replace(hook);
            EVENT_HOOK_CHAIN.with(|chain| chain.replace(Some(previous)));
        }
        Err(_) => {
            EVENT_HOOK.with(|installed| installed.set(false));
        }
    }
}

fn initialize_events(logic: &EventLogic<'_>, window: WindowGetter) {
    use i_slint_core::accessibility::AccessibleStringProperty;
    use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
    let sequence = std::rc::Rc::new(std::cell::Cell::new(0i32));
    logic.on_allocate(move || {
        let id = sequence.get().wrapping_add(1).max(1);
        sequence.set(id);
        id
    });
    let timers = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::<
        (i32, u8),
        (i_slint_core::item_tree::ItemWeak, std::rc::Rc<slint::Timer>),
    >::new()));
    let cancel_timers = timers.clone();
    logic.on_cancel(move |id, kind| {
        if let Some((_, timer)) = cancel_timers.borrow().get(&(id, kind as u8)) {
            timer.stop();
        }
    });
    let schedule_window = window.clone();
    let schedule_logic = logic.as_weak();
    logic.on_schedule(move |id, kind, delay| {
        if !matches!(
            kind,
            SwagEventKind::Debounce | SwagEventKind::MotionStart | SwagEventKind::MotionFinish
        ) {
            return;
        }
        let existing = timers.borrow().get(&(id, kind as u8)).cloned();
        let marker = existing
            .as_ref()
            .and_then(|(marker, _)| marker.upgrade())
            .or_else(|| find_event_marker(&schedule_window, id));
        let Some(marker) = marker else { return };
        let duration = std::time::Duration::from_millis(delay.max(0) as u64);
        if let Some((_, timer)) = existing {
            timer.set_interval(duration);
            timer.restart();
        } else {
            timers
                .borrow_mut()
                .retain(|_, (marker, _)| marker.upgrade().is_some());
            let timer = std::rc::Rc::new(slint::Timer::default());
            let marker = marker.downgrade();
            let callback_marker = marker.clone();
            let logic = schedule_logic.clone();
            timer.start(slint::TimerMode::SingleShot, duration, move || {
                if let (Some(logic), Some(marker)) = (logic.upgrade(), callback_marker.upgrade()) {
                    logic.set_kind(kind);
                    if let Some(touch) = marker.downcast::<i_slint_core::items::TouchArea>() {
                        touch.as_pin_ref().clicked.call(&());
                    }
                }
            });
            timers
                .borrow_mut()
                .insert((id, kind as u8), (marker, timer));
        }
    });
    let subscriptions = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::<
        i32,
        std::rc::Rc<EventSubscription>,
    >::new()));
    let pending = std::rc::Rc::new(std::cell::Cell::new(false));
    let requests = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::<
        i32,
        SwagEventOptions,
    >::new()));
    let weak_logic = logic.as_weak();
    let refresh_subscriptions = subscriptions.clone();
    let lazy_runtime = std::rc::Rc::new(LazyRuntime {
        window: window.clone(),
        epoch: Default::default(),
        idle: Default::default(),
        last_motion: Default::default(),
        preparation: Default::default(),
        queue: Default::default(),
        last_batch: Default::default(),
        batch_used: Default::default(),
    });
    logic.on_refresh(move |id| {
        if let Some(subscription) = refresh_subscriptions.borrow().get(&id).cloned() {
            subscription.trackers.borrow_mut().clear();
            subscription.observe();
        }
    });
    logic.on_configure(move |id, options| {
        if !event_options_enabled(&options) {
            requests.borrow_mut().remove(&id);
            subscriptions.borrow_mut().remove(&id);
            if EVENT_HOOK.with(|installed| installed.get()) {
                slint::Timer::single_shot(std::time::Duration::ZERO, clear_unused_event_hook);
            }
            return;
        }
        requests.borrow_mut().insert(id, options);
        if pending.replace(true) {
            return;
        }
        let (subscriptions, requests, pending, weak_logic, window, lazy_runtime) = (
            subscriptions.clone(),
            requests.clone(),
            pending.clone(),
            weak_logic.clone(),
            window.clone(),
            lazy_runtime.clone(),
        );
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            pending.set(false);
            let Some(adapter) = window() else { return };
            let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
            let Some(tree) = window.try_component() else {
                return;
            };
            subscriptions
                .borrow_mut()
                .retain(|_, subscription| subscription.marker.upgrade().is_some());
            let mut markers = std::collections::HashMap::new();
            for tree in std::iter::once(tree).chain(
                window
                    .active_popups()
                    .iter()
                    .map(|popup| popup.component.clone()),
            ) {
                ItemRc::new_root(tree).visit_descendants::<()>(|item| {
                    if let Some(id) = item
                        .accessible_string_property(AccessibleStringProperty::Id)
                        .and_then(|id| {
                            id.strip_prefix("swag-events-")
                                .and_then(|id| id.parse::<i32>().ok())
                        })
                    {
                        markers.insert(id, item.clone());
                    }
                    std::ops::ControlFlow::Continue(())
                });
            }
            let requests = std::mem::take(&mut *requests.borrow_mut());
            for (id, options) in requests {
                let previous = subscriptions.borrow_mut().remove(&id);
                let delivered = if options.lazy_adaptive {
                    previous
                        .as_ref()
                        .filter(|previous| previous.options.lazy_adaptive)
                        .and_then(|previous| previous.lazy_delivered.get())
                } else {
                    None
                };
                drop(previous);
                if !event_options_enabled(&options) {
                    continue;
                }
                let Some(marker) = markers.remove(&id) else {
                    continue;
                };
                let Some(root) = marker.parent_item(ParentItemTraversalMode::StopAtPopups) else {
                    continue;
                };
                let weak_marker = marker.downgrade();
                let emit_marker = weak_marker.clone();
                let emit_logic = weak_logic.clone();
                let subscription = std::rc::Rc::new(EventSubscription {
                    marker: weak_marker,
                    root: root.downgrade(),
                    options,
                    emit: std::rc::Rc::new(move |message| {
                        let (Some(logic), Some(marker)) =
                            (emit_logic.upgrade(), emit_marker.upgrade())
                        else {
                            return;
                        };
                        logic.set_kind(message.kind);
                        logic.set_pointer(message.pointer);
                        logic.set_selection(message.selection);
                        logic.set_key(message.key);
                        logic.set_value(message.value);
                        logic.set_source(message.source);
                        logic.set_state(message.state);
                        if let Some(touch) = marker.downcast::<i_slint_core::items::TouchArea>() {
                            touch.as_pin_ref().clicked.call(&());
                        }
                    }),
                    pointer: Default::default(),
                    trackers: Default::default(),
                    lazy_fired: Default::default(),
                    screen_state: Default::default(),
                    lazy_state: Default::default(),
                    lazy_delivered: std::cell::Cell::new(delivered),
                    lazy_sample: Default::default(),
                    lazy_runtime: lazy_runtime.clone(),
                });
                subscription.observe();
                if subscription.options.pointer
                    || subscription.options.clicks
                    || subscription.options.moving
                    || subscription.options.tracking
                    || subscription.options.keys
                {
                    register_event_hook(&subscription);
                }
                subscriptions.borrow_mut().insert(id, subscription);
            }
            clear_unused_event_hook();
        });
    });
}

impl SwagFormData {
    pub fn field(&self, name: &str) -> Option<SwagFormValue> {
        self.fields.iter().find(|field| field.name == name)
    }
}

fn initialize_state(logic: &SwagState<'_>) {
    use i_slint_core::properties::Property;
    use std::{cell::RefCell, collections::HashMap, rc::Rc};
    let entries = Rc::new(RefCell::new(HashMap::<
        slint::SharedString,
        std::pin::Pin<Rc<Property<Option<SwagFormValue>>>>,
    >::new()));
    let entry = {
        let entries = entries.clone();
        Rc::new(move |key: slint::SharedString| {
            entries
                .borrow_mut()
                .entry(key)
                .or_insert_with(|| Rc::pin(Property::new(None)))
                .clone()
        })
    };
    let read = entry.clone();
    logic.on_get(move |key| read(key).as_ref().get().unwrap_or_default());
    let read = entry.clone();
    logic.on_contains(move |key| read(key).as_ref().get().is_some());
    let write = Rc::new(move |key: slint::SharedString, mut value: SwagFormValue| {
        let target = entry(key);
        let previous = target.as_ref().get_untracked();
        if let Some(previous) = &previous
            && (previous.values == value.values
                || (previous.values.row_count() == value.values.row_count()
                    && previous.values.iter().eq(value.values.iter())))
        {
            value.values = previous.values.clone();
        } else {
            value.values = if value.values.row_count() == 0 {
                Default::default()
            } else {
                widget_model(value.values.iter().collect())
            };
        }
        target.set(Some(value));
    });
    let set = write.clone();
    logic.on_set(move |key, value| {
        if !key.is_empty() {
            set(key, value);
        }
    });
    logic.on_update(move |values| {
        for value in values.iter() {
            if !value.name.is_empty() {
                write(value.name.clone(), value);
            }
        }
    });
    let remove = entries.clone();
    logic.on_remove(move |key| {
        let entry = remove.borrow_mut().remove(&key);
        if let Some(entry) = entry {
            entry.set(None);
        }
    });
    logic.on_clear(move || {
        let previous = std::mem::take(&mut *entries.borrow_mut());
        for entry in previous.into_values() {
            entry.set(None);
        }
    });
}

fn initialize_forms(logic: &FormLogic<'_>, window: WindowGetter) {
    use i_slint_core::accessibility::AccessibleStringProperty;
    use i_slint_core::item_tree::{ItemRc, ItemWeak, ParentItemTraversalMode};
    let sequence = std::cell::Cell::new(0i32);
    logic.on_allocate(move || {
        let id = sequence.get().wrapping_add(1).max(1);
        sequence.set(id);
        id
    });
    let captures = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Vec<SwagFormValue>>::new()));
    let capture_values = captures.clone();
    logic.on_capture(move |mut field| {
        if !field.name.is_empty() && field.values.row_count() > 0 {
            field.values = widget_model(field.values.iter().collect());
        }
        if let Some(values) = capture_values.borrow_mut().last_mut() {
            values.push(field);
        }
    });
    let roots = std::cell::RefCell::new(std::collections::HashMap::<i32, ItemWeak>::new());
    logic.on_collect(move |id, name, include_disabled| {
        let cached = roots.borrow().get(&id).and_then(ItemWeak::upgrade);
        let root = cached.or_else(|| {
            let adapter = window()?;
            let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
            let tree = window.try_component()?;
            let expected = format!("swag-form-root-{id}");
            let trees: Vec<_> = std::iter::once(tree)
                .chain(
                    window
                        .active_popups()
                        .iter()
                        .map(|popup| popup.component.clone()),
                )
                .collect();
            for tree in trees {
                if let Some(root) = ItemRc::new_root(tree).visit_descendants(|item| {
                    if item
                        .accessible_string_property(AccessibleStringProperty::Id)
                        .is_some_and(|value| value == expected)
                    {
                        std::ops::ControlFlow::Break(item.clone())
                    } else {
                        std::ops::ControlFlow::Continue(())
                    }
                }) {
                    roots
                        .borrow_mut()
                        .retain(|_, item| item.upgrade().is_some());
                    roots.borrow_mut().insert(id, root.downgrade());
                    return Some(root);
                }
            }
            None
        });
        let Some(root) = root else {
            return SwagFormData {
                name,
                fields: Default::default(),
            };
        };
        let mut fields = Vec::new();
        root.visit_descendants::<()>(|item| {
            if item
                .accessible_string_property(AccessibleStringProperty::Id)
                .as_deref()
                != Some("swag-form-field")
            {
                return std::ops::ControlFlow::Continue(());
            }
            let mut parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
            while let Some(ancestor) = parent {
                if ancestor
                    .accessible_string_property(AccessibleStringProperty::Id)
                    .is_some_and(|id| id.starts_with("swag-form-root-"))
                {
                    if ancestor == root {
                        fields.push(item.downgrade());
                    }
                    break;
                }
                parent = ancestor.parent_item(ParentItemTraversalMode::StopAtPopups);
            }
            std::ops::ControlFlow::Continue(())
        });
        captures.borrow_mut().push(Vec::with_capacity(fields.len()));
        for field in fields {
            if let Some(field) = field
                .upgrade()
                .and_then(|field| field.downcast::<i_slint_core::items::TouchArea>())
            {
                field.as_pin_ref().clicked.call(&());
            }
        }
        let fields = captures
            .borrow_mut()
            .pop()
            .unwrap_or_default()
            .into_iter()
            .filter(|field| !field.name.is_empty() && (include_disabled || field.enabled))
            .collect();
        SwagFormData {
            name,
            fields: widget_model(fields),
        }
    });
}

fn widget_model<T: Clone + 'static>(values: Vec<T>) -> slint::ModelRc<T> {
    std::rc::Rc::new(slint::VecModel::from(values)).into()
}

fn normalized_number(value: f32, minimum: f32, maximum: f32, step: f32) -> f32 {
    let minimum = if minimum.is_finite() { minimum } else { 0.0 };
    let maximum = if maximum.is_finite() {
        maximum.max(minimum)
    } else {
        minimum
    };
    let value = if value.is_finite() { value } else { minimum };
    let value = if step.is_finite() && step > 0.0 {
        minimum as f64 + ((value as f64 - minimum as f64) / step as f64).round() * step as f64
    } else {
        value as f64
    };
    (value as f32).clamp(minimum, maximum)
}

fn next_selectable(
    length: usize,
    current: i32,
    direction: i32,
    allowed: impl Fn(usize) -> bool,
) -> i32 {
    if length == 0 {
        return -1;
    }
    let step = if direction < 0 { -1 } else { 1 };
    let mut index = if current < 0 {
        if step > 0 { -1 } else { 0 }
    } else {
        current.min(length as i32)
    };
    for _ in 0..length {
        index = (index + step).rem_euclid(length as i32);
        if allowed(index as usize) {
            return index;
        }
    }
    -1
}

fn table_order(rows: &slint::ModelRc<SwagTableRow>, column: i32, ascending: bool) -> Vec<i32> {
    rows.model_tracker().track_row_count_changes();
    let mut order: Vec<i32> = (0..rows.row_count() as i32).collect();
    if column < 0 {
        return order;
    }
    let values: Vec<(Option<f64>, String)> = (0..rows.row_count())
        .map(|index| {
            let row = rows.row_data_tracked(index).unwrap_or_default();
            row.cells.model_tracker().track_row_count_changes();
            let text = row
                .cells
                .row_data_tracked(column as usize)
                .unwrap_or_default();
            let number = text
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite());
            (number, text.to_lowercase())
        })
        .collect();
    order.sort_by(|left, right| {
        let left = &values[*left as usize];
        let right = &values[*right as usize];
        let comparison = match (left.0, right.0) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => left.1.cmp(&right.1),
        };
        if ascending {
            comparison
        } else {
            comparison.reverse()
        }
    });
    order
}

fn tree_rows(
    nodes: &slint::ModelRc<SwagTreeNode>,
    expanded: &[slint::SharedString],
) -> Vec<SwagTreeRow> {
    let nodes: Vec<SwagTreeNode> = nodes.iter().collect();
    let mut ids = std::collections::HashMap::new();
    for (index, node) in nodes.iter().enumerate() {
        ids.entry(node.id.as_str()).or_insert(index);
    }
    let mut children = vec![Vec::new(); nodes.len()];
    let mut roots = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        if let Some(parent) = ids
            .get(node.parent_id.as_str())
            .copied()
            .filter(|parent| *parent != index && !node.parent_id.is_empty())
        {
            children[parent].push(index);
        } else {
            roots.push(index);
        }
    }
    let expanded: std::collections::HashSet<&str> = expanded.iter().map(|id| id.as_str()).collect();
    let mut visited = vec![false; nodes.len()];
    let mut output = Vec::new();
    for root in roots.into_iter().chain(0..nodes.len()) {
        let mut stack = vec![(root, 0, true)];
        while let Some((index, depth, visible)) = stack.pop() {
            if visited[index] {
                continue;
            }
            visited[index] = true;
            let open = expanded.contains(nodes[index].id.as_str());
            if visible {
                output.push(SwagTreeRow {
                    node: nodes[index].clone(),
                    source_index: index as i32,
                    depth,
                    has_children: !children[index].is_empty(),
                    expanded: open,
                });
            }
            for child in children[index].iter().rev() {
                stack.push((*child, depth + 1, visible && open));
            }
        }
    }
    output
}

fn normalized_date(date: SwagDate) -> chrono::NaiveDate {
    let year = date.year.clamp(1, 9999);
    let month = date.month.clamp(1, 12) as u32;
    let mut day = date.day.clamp(1, 31) as u32;
    loop {
        if let Some(date) = chrono::NaiveDate::from_ymd_opt(year, month, day) {
            return date;
        }
        day -= 1;
    }
}

fn public_date(date: chrono::NaiveDate) -> SwagDate {
    use chrono::Datelike;
    SwagDate {
        year: date.year(),
        month: date.month() as i32,
        day: date.day() as i32,
    }
}

fn bounded_date(date: SwagDate, minimum: SwagDate, maximum: SwagDate) -> SwagDate {
    let minimum = normalized_date(minimum);
    let maximum = normalized_date(maximum).max(minimum);
    public_date(normalized_date(date).clamp(minimum, maximum))
}

fn calendar_days(year: i32, month: i32) -> Vec<SwagCalendarDay> {
    use chrono::Datelike;
    let first = normalized_date(SwagDate {
        year,
        month,
        day: 1,
    });
    let start = first - chrono::Duration::days(first.weekday().num_days_from_monday() as i64);
    (0..42)
        .map(|offset| {
            let date = start + chrono::Duration::days(offset);
            SwagCalendarDay {
                date: public_date(date),
                in_month: date.month() == first.month(),
            }
        })
        .collect()
}

fn shift_date(date: SwagDate, delta: i32) -> SwagDate {
    use chrono::Datelike;
    let minimum = chrono::NaiveDate::from_ymd_opt(1, 1, 1)
        .unwrap()
        .num_days_from_ce() as i64;
    let maximum = chrono::NaiveDate::from_ymd_opt(9999, 12, 31)
        .unwrap()
        .num_days_from_ce() as i64;
    let day =
        (normalized_date(date).num_days_from_ce() as i64 + delta as i64).clamp(minimum, maximum);
    public_date(chrono::NaiveDate::from_num_days_from_ce_opt(day as i32).unwrap())
}

fn chart_sample_indices(
    count: usize,
    point: impl Fn(usize) -> (f32, f32),
    downsample: bool,
) -> Option<Vec<usize>> {
    if !downsample || count < 2 {
        return None;
    }
    let origin = point(0).0;
    let buckets = (point(count - 1).0 - origin).ceil().max(1.0) as usize;
    if count <= buckets.saturating_mul(4) {
        return None;
    }
    let mut sampled = Vec::with_capacity(buckets.saturating_mul(4).min(count));
    let mut start = 0;
    while start < count {
        let (x, value) = point(start);
        let bucket = ((x - origin).floor().max(0.0) as usize).min(buckets - 1);
        let mut end = start + 1;
        let (mut minimum, mut maximum) = (start, start);
        let (mut minimum_value, mut maximum_value) = (value, value);
        while end < count {
            let (x, value) = point(end);
            if ((x - origin).floor().max(0.0) as usize).min(buckets - 1) != bucket {
                break;
            }
            if value < minimum_value {
                minimum = end;
                minimum_value = value;
            }
            if value > maximum_value {
                maximum = end;
                maximum_value = value;
            }
            end += 1;
        }
        let mut indices = [start, minimum, maximum, end - 1];
        indices.sort_unstable();
        let mut previous = None;
        for index in indices {
            if previous != Some(index) {
                sampled.push(index);
                previous = Some(index);
            }
        }
        start = end;
    }
    Some(sampled)
}

fn chart_render_samples(
    points: &[SwagChartSample],
    downsample: bool,
) -> std::borrow::Cow<'_, [SwagChartSample]> {
    match chart_sample_indices(
        points.len(),
        |index| (points[index].x, points[index].value),
        downsample,
    ) {
        Some(indices) => std::borrow::Cow::Owned(
            indices
                .into_iter()
                .map(|index| points[index].clone())
                .collect(),
        ),
        None => std::borrow::Cow::Borrowed(points),
    }
}

#[derive(Clone)]
struct ChartSnapshot<T> {
    chunks: std::rc::Rc<Vec<std::rc::Rc<Vec<T>>>>,
    length: usize,
}

impl<T: Clone> ChartSnapshot<T> {
    fn new(values: impl IntoIterator<Item = T>) -> Self {
        let mut values = values.into_iter().peekable();
        let mut chunks = Vec::new();
        let mut length = 0;
        while values.peek().is_some() {
            let chunk: Vec<_> = values.by_ref().take(256).collect();
            length += chunk.len();
            chunks.push(std::rc::Rc::new(chunk));
        }
        Self {
            chunks: std::rc::Rc::new(chunks),
            length,
        }
    }
    fn len(&self) -> usize {
        self.length
    }
    fn get(&self, index: usize) -> Option<&T> {
        self.chunks.get(index / 256)?.get(index % 256)
    }
    fn iter(&self) -> impl Iterator<Item = &T> {
        self.chunks.iter().flat_map(|chunk| chunk.iter())
    }
    fn resize(&mut self, length: usize, mut read: impl FnMut(usize) -> T) {
        let chunks = std::rc::Rc::make_mut(&mut self.chunks);
        if length < self.length {
            chunks.truncate(length.div_ceil(256));
            if let Some(last) = chunks.last_mut() {
                std::rc::Rc::make_mut(last).truncate((length - 1) % 256 + 1);
            }
        } else {
            for index in self.length..length {
                if index % 256 == 0 {
                    chunks.push(std::rc::Rc::new(Vec::with_capacity(256)));
                }
                std::rc::Rc::make_mut(chunks.last_mut().unwrap()).push(read(index));
            }
        }
        self.length = length;
    }
    fn set(&mut self, index: usize, value: T) {
        if index < self.length {
            std::rc::Rc::make_mut(&mut std::rc::Rc::make_mut(&mut self.chunks)[index / 256])
                [index % 256] = value;
        }
    }
}

#[derive(Default)]
struct ChartDirty {
    reset: bool,
    rows: std::collections::BTreeSet<usize>,
    structure: Option<usize>,
}

struct ChartPeer {
    dirty: std::rc::Rc<std::cell::RefCell<ChartDirty>>,
    revision: std::pin::Pin<std::rc::Rc<i_slint_core::Property<u64>>>,
    limit: std::cell::Cell<usize>,
}

impl i_slint_core::model::ModelChangeListener for ChartPeer {
    fn row_changed(self: std::pin::Pin<&Self>, row: usize) {
        if row < self.limit.get() {
            let mut dirty = self.dirty.borrow_mut();
            if !dirty.reset {
                if dirty.rows.len() < 4096 {
                    dirty.rows.insert(row);
                } else {
                    dirty.reset = true;
                    dirty.rows.clear();
                }
            }
            self.revision
                .as_ref()
                .set(self.revision.as_ref().get_untracked().wrapping_add(1));
        }
    }
    fn row_added(self: std::pin::Pin<&Self>, index: usize, _: usize) {
        let mut dirty = self.dirty.borrow_mut();
        dirty.structure = Some(dirty.structure.map_or(index, |old| old.min(index)));
        self.revision
            .as_ref()
            .set(self.revision.as_ref().get_untracked().wrapping_add(1));
    }
    fn row_removed(self: std::pin::Pin<&Self>, index: usize, count: usize) {
        self.row_added(index, count);
    }
    fn reset(self: std::pin::Pin<&Self>) {
        self.dirty.borrow_mut().reset = true;
        self.revision
            .as_ref()
            .set(self.revision.as_ref().get_untracked().wrapping_add(1));
    }
}

struct ChartSource<T: Clone + 'static> {
    peer: std::pin::Pin<Box<i_slint_core::model::ModelChangeListenerContainer<ChartPeer>>>,
    model: slint::ModelRc<T>,
    snapshot: ChartSnapshot<T>,
}

impl<T: Clone + 'static> ChartSource<T> {
    fn new(model: slint::ModelRc<T>) -> Self {
        let peer = Box::pin(i_slint_core::model::ModelChangeListenerContainer::new(
            ChartPeer {
                dirty: std::rc::Rc::new(std::cell::RefCell::new(ChartDirty {
                    reset: true,
                    ..Default::default()
                })),
                revision: std::rc::Rc::pin(i_slint_core::Property::new(0)),
                limit: std::cell::Cell::new(usize::MAX),
            },
        ));
        model
            .model_tracker()
            .attach_peer(peer.as_ref().model_peer());
        Self {
            peer,
            model,
            snapshot: ChartSnapshot::new([]),
        }
    }
    fn sync(
        &mut self,
        model: slint::ModelRc<T>,
        limit: usize,
    ) -> (
        Option<std::collections::BTreeSet<usize>>,
        std::collections::BTreeSet<usize>,
    ) {
        if self.model != model {
            *self = Self::new(model);
        }
        let peer = self.peer.as_ref().get();
        peer.limit.set(limit);
        let _ = peer.revision.as_ref().get();
        let dirty = std::mem::take(&mut *peer.dirty.borrow_mut());
        let length = self.model.row_count().min(limit);
        let old_length = self.snapshot.len();
        if dirty.reset
            || dirty
                .structure
                .is_some_and(|index| index < old_length.min(length))
        {
            self.snapshot = ChartSnapshot::new(self.model.iter().take(length));
            return (None, (0..self.snapshot.chunks.len()).collect());
        }
        let mut chunks = std::collections::BTreeSet::new();
        if old_length != length {
            self.snapshot
                .resize(length, |index| self.model.row_data(index).unwrap());
            chunks.extend(old_length.min(length) / 256..length.div_ceil(256));
        }
        for &index in &dirty.rows {
            if index < length {
                if let Some(value) = self.model.row_data(index) {
                    self.snapshot.set(index, value);
                    chunks.insert(index / 256);
                }
            }
        }
        (
            if old_length != length {
                None
            } else {
                Some(dirty.rows)
            },
            chunks,
        )
    }
}

struct ChartBuckets {
    key: (usize, usize, u32),
    ranges: Vec<(usize, usize)>,
    indices: Vec<Vec<usize>>,
}

struct ChartSeriesCache {
    source: ChartSource<f32>,
    extrema: Vec<(f64, f64, usize)>,
    dirty: Option<std::collections::BTreeSet<usize>>,
    buckets: Option<ChartBuckets>,
}

impl ChartSeriesCache {
    fn sync(&mut self, model: slint::ModelRc<f32>) {
        let (rows, chunks) = self.source.sync(model, usize::MAX);
        match (&mut self.dirty, rows) {
            (Some(old), Some(rows)) => old.extend(rows),
            _ => self.dirty = None,
        }
        if self.dirty.as_ref().is_some_and(|rows| rows.len() > 4096) {
            self.dirty = None;
        }
        self.extrema.resize(
            self.source.snapshot.chunks.len(),
            (f64::INFINITY, f64::NEG_INFINITY, 0),
        );
        for chunk in chunks {
            if let Some(values) = self.source.snapshot.chunks.get(chunk) {
                self.extrema[chunk] = values.iter().fold(
                    (f64::INFINITY, f64::NEG_INFINITY, 0),
                    |(min, max, gaps), value| {
                        if value.is_finite() {
                            (min.min(*value as f64), max.max(*value as f64), gaps)
                        } else {
                            (min, max, gaps + 1)
                        }
                    },
                );
            }
        }
    }
    fn render_points(
        &mut self,
        projection: &ChartSamples,
        downsample: bool,
    ) -> Vec<SwagChartSample> {
        let length = projection.values.len();
        if !downsample || length < 2 || self.extrema.iter().any(|entry| entry.2 > 0) {
            self.buckets = None;
            return projection.render_points(downsample);
        }
        let origin = projection.x(0);
        let count = (projection.x(length - 1) - origin).ceil().max(1.0) as usize;
        if length <= count.saturating_mul(4) {
            return projection.render_points(false);
        }
        let key = (projection.count, length, projection.width.to_bits());
        let bucket =
            |index| ((projection.x(index) - origin).floor().max(0.0) as usize).min(count - 1);
        if self.buckets.as_ref().is_none_or(|cache| cache.key != key) {
            let mut ranges = vec![(0, 0); count];
            for index in 0..length {
                let range = &mut ranges[bucket(index)];
                if range.0 == range.1 {
                    range.0 = index;
                }
                range.1 = index + 1;
            }
            self.buckets = Some(ChartBuckets {
                key,
                ranges,
                indices: vec![Vec::new(); count],
            });
            self.dirty = None;
        }
        let cache = self.buckets.as_mut().unwrap();
        let dirty = self.dirty.take().map(|rows| {
            rows.into_iter()
                .filter(|index| *index < length)
                .map(bucket)
                .collect::<std::collections::BTreeSet<_>>()
        });
        let changed: Vec<_> =
            dirty.map_or_else(|| (0..count).collect(), |rows| rows.into_iter().collect());
        for index in changed {
            let (start, end) = cache.ranges[index];
            if start == end {
                continue;
            }
            let mut min = start;
            let mut max = start;
            for point in start + 1..end {
                if projection.values.get(point).unwrap() < projection.values.get(min).unwrap() {
                    min = point;
                }
                if projection.values.get(point).unwrap() > projection.values.get(max).unwrap() {
                    max = point;
                }
            }
            let mut indices = vec![start, min, max, end - 1];
            indices.sort_unstable();
            indices.dedup();
            cache.indices[index] = indices;
        }
        self.dirty = Some(Default::default());
        cache
            .indices
            .iter()
            .flatten()
            .map(|index| projection.point(*index, false))
            .collect()
    }
}

struct ChartCache {
    series: std::cell::RefCell<Vec<ChartSeriesCache>>,
    labels: std::cell::RefCell<ChartSource<slint::SharedString>>,
}

struct ChartSamples {
    values: ChartSnapshot<f32>,
    labels: std::rc::Rc<ChartSnapshot<slint::SharedString>>,
    _cache: Option<std::rc::Rc<ChartCache>>,
    count: usize,
    width: f32,
    height: f32,
    minimum: f64,
    range: f64,
    kind: ChartKind,
    series_index: usize,
    series_count: usize,
}

impl ChartSamples {
    fn x(&self, index: usize) -> f32 {
        if self.count == 1 {
            self.width / 2.0
        } else {
            index as f32 / (self.count - 1) as f32 * self.width
        }
    }

    fn normalized(&self, value: f32) -> f32 {
        ((value as f64 - self.minimum) / self.range).clamp(0.0, 1.0) as f32
    }

    fn point(&self, index: usize, with_label: bool) -> SwagChartSample {
        let raw = self.values.get(index).copied().unwrap_or(f32::NAN);
        let valid = raw.is_finite();
        let value = if valid { raw } else { 0.0 };
        let mut point = SwagChartSample {
            x: self.x(index),
            y: self.height * (1.0 - self.normalized(value)),
            value,
            valid,
            index: index as i32,
            label: if with_label {
                self.labels
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| (index + 1).to_string().into())
            } else {
                Default::default()
            },
            ..Default::default()
        };
        if self.kind == ChartKind::Bars || (self.kind == ChartKind::Steam && self.series_index == 0)
        {
            let baseline = self.height * (1.0 - self.normalized(0.0));
            let slot = self.width / self.count as f32;
            let group = if self.kind == ChartKind::Steam {
                1
            } else {
                self.series_count
            };
            point.width = (slot
                * if self.kind == ChartKind::Steam {
                    0.82
                } else {
                    0.7
                }
                / group as f32)
                .max(0.0);
            point.x = index as f32 * slot + slot * 0.15 + self.series_index as f32 * point.width;
            point.height = if valid {
                (point.y - baseline).abs()
            } else {
                0.0
            };
            point.y = point.y.min(baseline);
        } else if self.kind == ChartKind::HorizontalBars {
            let slot = self.height / self.count as f32;
            let zero = self.width * self.normalized(0.0);
            let end = self.width * self.normalized(value);
            point.x = zero.min(end);
            point.y = index as f32 * slot
                + slot * 0.15
                + self.series_index as f32 * slot * 0.7 / self.series_count as f32;
            point.width = if valid { (end - zero).abs() } else { 0.0 };
            point.height = slot * 0.7 / self.series_count as f32;
        }
        point
    }

    fn render_points(&self, downsample: bool) -> Vec<SwagChartSample> {
        let mut points = Vec::new();
        let mut offset = 0;
        while offset < self.values.len() {
            while offset < self.values.len() && !self.values.get(offset).unwrap().is_finite() {
                offset += 1;
            }
            let start = offset;
            while offset < self.values.len() && self.values.get(offset).unwrap().is_finite() {
                offset += 1;
            }
            if start < offset {
                if !points.is_empty() {
                    points.push(SwagChartSample::default());
                }
                match chart_sample_indices(
                    offset - start,
                    |index| {
                        (
                            self.x(start + index),
                            *self.values.get(start + index).unwrap(),
                        )
                    },
                    downsample,
                ) {
                    Some(indices) => points.extend(
                        indices
                            .into_iter()
                            .map(|index| self.point(start + index, false)),
                    ),
                    None => points.extend((start..offset).map(|index| self.point(index, false))),
                }
            }
        }
        points
    }
}

impl slint::Model for ChartSamples {
    type Data = SwagChartSample;
    fn row_count(&self) -> usize {
        self.count
    }
    fn row_data(&self, index: usize) -> Option<Self::Data> {
        (index < self.count).then(|| self.point(index, true))
    }
    fn model_tracker(&self) -> &dyn slint::ModelTracker {
        &()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn chart_line(points: &[SwagChartSample], kind: ChartKind, smooth: bool) -> String {
    use std::fmt::Write;
    let mut path = String::new();
    let mut previous: Option<&SwagChartSample> = None;
    for (index, point) in points.iter().enumerate() {
        if !point.valid {
            previous = None;
            continue;
        }
        if let Some(from) = previous {
            if kind == ChartKind::Step {
                write!(path, "H{:.3}V{:.3}", point.x, point.y).unwrap();
            } else if smooth && kind != ChartKind::Steam {
                let left = index
                    .checked_sub(2)
                    .and_then(|i| points.get(i))
                    .filter(|p| p.valid)
                    .unwrap_or(from);
                let right = points.get(index + 1).filter(|p| p.valid).unwrap_or(point);
                let slope = (point.y - from.y) / (point.x - from.x).max(0.001);
                let tangent = |a: &SwagChartSample, b: &SwagChartSample, c: &SwagChartSample| {
                    let first = (b.y - a.y) / (b.x - a.x).max(0.001);
                    let second = (c.y - b.y) / (c.x - b.x).max(0.001);
                    if first * second <= 0.0 {
                        0.0
                    } else {
                        (first + second) * 0.5
                    }
                };
                let limit = 3.0 * slope.abs();
                let start = tangent(left, from, point).clamp(-limit, limit);
                let end = tangent(from, point, right).clamp(-limit, limit);
                let third = (point.x - from.x) / 3.0;
                write!(
                    path,
                    "C{:.3},{:.3} {:.3},{:.3} {:.3},{:.3}",
                    from.x + third,
                    from.y + start * third,
                    point.x - third,
                    point.y - end * third,
                    point.x,
                    point.y
                )
                .unwrap();
            } else {
                write!(path, "L{:.3},{:.3}", point.x, point.y).unwrap();
            }
        } else {
            write!(path, "M{:.3},{:.3}", point.x, point.y).unwrap();
        }
        previous = Some(point);
    }
    path
}

fn chart_geometry(
    series: slint::ModelRc<SwagChartSeries>,
    data: slint::ModelRc<f32>,
    labels: slint::ModelRc<slint::SharedString>,
    options: SwagChartOptions,
) -> SwagChartGeometry {
    chart_geometry_cached(series, data, labels, options, None)
}

fn chart_geometry_cached(
    series: slint::ModelRc<SwagChartSeries>,
    data: slint::ModelRc<f32>,
    labels: slint::ModelRc<slint::SharedString>,
    options: SwagChartOptions,
    cache: Option<std::rc::Rc<ChartCache>>,
) -> SwagChartGeometry {
    use std::fmt::Write;
    series
        .model_tracker()
        .track_any_change(series.row_count(), i_slint_core::InternalToken);
    if cache.is_none() {
        labels
            .model_tracker()
            .track_any_change(labels.row_count(), i_slint_core::InternalToken);
    }
    let width = if options.width.is_finite() {
        options.width.clamp(0.0, 100_000.0)
    } else {
        0.0
    };
    let height = if options.height.is_finite() {
        options.height.clamp(0.0, 100_000.0)
    } else {
        0.0
    };
    if width < 1.0 || height < 1.0 {
        return Default::default();
    }
    let mut series_list: Vec<_> = if series.row_count() == 0 {
        vec![SwagChartSeries {
            values: data,
            tint: options.tint,
            ..Default::default()
        }]
    } else {
        series.iter().collect()
    };
    if options.kind == ChartKind::Donut {
        series_list.truncate(1);
    }
    if cache.is_none() {
        for series in &series_list {
            series
                .values
                .model_tracker()
                .track_any_change(series.values.row_count(), i_slint_core::InternalToken);
        }
    }
    let count = series_list
        .iter()
        .map(|s| s.values.row_count())
        .max()
        .unwrap_or(0);
    if count == 0 {
        if cache.is_some() {
            for series in &series_list {
                series
                    .values
                    .model_tracker()
                    .track_any_change(0, i_slint_core::InternalToken);
            }
        }
        return Default::default();
    }
    let (snapshots, labels, mut minimum, mut maximum) = if let Some(cache) = &cache {
        let mut sources = cache.series.borrow_mut();
        sources.truncate(series_list.len());
        while sources.len() < series_list.len() {
            let index = sources.len();
            sources.push(ChartSeriesCache {
                source: ChartSource::new(series_list[index].values.clone()),
                extrema: Vec::new(),
                dirty: None,
                buckets: None,
            });
        }
        let mut minimum = f64::INFINITY;
        let mut maximum = f64::NEG_INFINITY;
        let mut snapshots = Vec::new();
        for (source, series) in sources.iter_mut().zip(&series_list) {
            source.sync(series.values.clone());
            for &(min, max, _) in &source.extrema {
                minimum = minimum.min(min);
                maximum = maximum.max(max);
            }
            snapshots.push(source.source.snapshot.clone());
        }
        let mut saved_labels = cache.labels.borrow_mut();
        saved_labels.sync(labels, count);
        (
            snapshots,
            std::rc::Rc::new(saved_labels.snapshot.clone()),
            minimum,
            maximum,
        )
    } else {
        let snapshots: Vec<_> = series_list
            .iter()
            .map(|series| ChartSnapshot::new(series.values.iter()))
            .collect();
        let (minimum, maximum) = snapshots
            .iter()
            .flat_map(|values| values.iter().copied())
            .filter(|value| value.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                (min.min(value as f64), max.max(value as f64))
            });
        (
            snapshots,
            std::rc::Rc::new(ChartSnapshot::new(labels.iter().take(count))),
            minimum,
            maximum,
        )
    };
    if options.include_zero {
        minimum = minimum.min(0.0);
        maximum = maximum.max(0.0);
    }
    if !options.auto_range
        && options.minimum.is_finite()
        && options.maximum.is_finite()
        && options.maximum > options.minimum
    {
        minimum = options.minimum as f64;
        maximum = options.maximum as f64;
    }
    if !minimum.is_finite() || !maximum.is_finite() {
        minimum = 0.0;
        maximum = 1.0;
    }
    if maximum <= minimum {
        let padding = (minimum.abs() * 0.1).max(1.0);
        minimum -= padding;
        maximum += padding;
    }
    let range = (maximum - minimum).max(f64::EPSILON);
    let normalized = |value: f32| ((value as f64 - minimum) / range).clamp(0.0, 1.0) as f32;
    let baseline = height * (1.0 - normalized(0.0));
    let palette = [
        options.tint,
        slint::Color::from_rgb_u8(101, 197, 123),
        slint::Color::from_rgb_u8(174, 133, 246),
        slint::Color::from_rgb_u8(242, 171, 90),
        slint::Color::from_rgb_u8(239, 116, 153),
    ];
    let label = |index: usize| {
        labels
            .get(index)
            .cloned()
            .unwrap_or_else(|| (index + 1).to_string().into())
    };
    let tick_text = |value: f32| -> slint::SharedString {
        let text = if value.abs() >= 1000.0 {
            format!("{:.1}k", value / 1000.0)
        } else {
            format!("{value:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        };
        text.into()
    };
    let mut ticks = Vec::new();
    let mut axis_labels = Vec::new();
    let mut shapes = Vec::new();
    let mut samples = slint::ModelRc::default();
    for (series_index, (series, values)) in series_list.iter().zip(snapshots).enumerate() {
        let tint = if series.tint.alpha() == 0 {
            palette[series_index % palette.len()]
        } else {
            series.tint
        };
        let has_line = matches!(
            options.kind,
            ChartKind::Line | ChartKind::Area | ChartKind::Step
        ) || (options.kind == ChartKind::Steam && series_index > 0);
        let projected = options.performance_mode == PerformanceMode::SuperPerformance
            && options.kind != ChartKind::Donut;
        let projection = ChartSamples {
            values,
            labels: labels.clone(),
            _cache: cache.clone(),
            count,
            width,
            height,
            minimum,
            range,
            kind: options.kind,
            series_index,
            series_count: series_list.len(),
        };
        let mut points = if projected {
            if has_line {
                if let Some(cache) = &cache {
                    cache.series.borrow_mut()[series_index]
                        .render_points(&projection, options.downsample)
                } else {
                    projection.render_points(options.downsample)
                }
            } else {
                Vec::new()
            }
        } else {
            (0..count)
                .map(|index| projection.point(index, true))
                .collect()
        };
        if options.kind == ChartKind::Donut {
            if series_index > 0 {
                break;
            }
            let total: f64 = points
                .iter()
                .map(|p| {
                    if p.valid {
                        p.value.max(0.0) as f64
                    } else {
                        0.0
                    }
                })
                .sum();
            let mut turn = 0.0f32;
            let radius = (width.min(height) / 2.0 - 3.0).max(0.0);
            let inner = radius * 0.62;
            let cx = width / 2.0;
            let cy = height / 2.0;
            for point in &mut points {
                let fraction = if total > 0.0 {
                    (point.value.max(0.0) as f64 / total) as f32
                } else {
                    0.0
                };
                point.start = turn;
                point.end = (turn + fraction).min(1.0);
                if fraction > 0.0 {
                    let gap = fraction.min(0.006) * 0.5;
                    let start = (turn + gap) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let end =
                        (point.end - gap) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    let large = i32::from(end - start > std::f32::consts::PI);
                    let area = format!(
                        "M{},{}A{radius},{radius} 0 {large} 1 {},{}L{},{}A{inner},{inner} 0 {large} 0 {},{}Z",
                        cx + radius * start.cos(),
                        cy + radius * start.sin(),
                        cx + radius * end.cos(),
                        cy + radius * end.sin(),
                        cx + inner * end.cos(),
                        cy + inner * end.sin(),
                        cx + inner * start.cos(),
                        cy + inner * start.sin()
                    );
                    shapes.push(SwagChartShape {
                        area: area.into(),
                        tint: palette[point.index as usize % palette.len()],
                        name: point.label.clone(),
                        points: widget_model(vec![point.clone()]),
                        ..Default::default()
                    });
                }
                turn = point.end;
            }
            samples = widget_model(points);
            break;
        }
        let mut line = String::new();
        let mut area = String::new();
        let has_area = matches!(options.kind, ChartKind::Area | ChartKind::Step);
        if has_line {
            for run in points.split(|p| !p.valid).filter(|run| !run.is_empty()) {
                let rendered = chart_render_samples(run, options.downsample && !projected);
                let segment = chart_line(&rendered, options.kind, options.smooth);
                line.push_str(&segment);
                if has_area {
                    area.push_str(&segment);
                    write!(
                        area,
                        "L{:.3},{baseline:.3}L{:.3},{baseline:.3}Z",
                        run.last().unwrap().x,
                        run[0].x
                    )
                    .unwrap();
                }
            }
        }
        let points: slint::ModelRc<SwagChartSample> = if projected {
            std::rc::Rc::new(projection).into()
        } else {
            widget_model(points)
        };
        if series_index == 0 {
            samples = points.clone();
        }
        shapes.push(SwagChartShape {
            line: line.into(),
            area: area.into(),
            tint,
            name: series.name.clone(),
            points,
        });
    }
    if options.kind != ChartKind::Donut {
        for index in 0..5 {
            let fraction = index as f32 / 4.0;
            let value = minimum as f64 + range * (1.0 - fraction as f64);
            ticks.push(SwagChartTick {
                position: height * fraction,
                text: tick_text(value as f32),
            });
        }
        for index in 0..count.min(5) {
            let point = if count <= 5 {
                index
            } else {
                index * (count - 1) / 4
            };
            axis_labels.push(SwagChartTick {
                position: if count == 1 {
                    width / 2.0
                } else {
                    point as f32 / (count - 1) as f32 * width
                },
                text: label(point),
            });
        }
        if options.kind == ChartKind::HorizontalBars {
            ticks = (0..count)
                .map(|index| SwagChartTick {
                    position: (index as f32 + 0.5) * height / count as f32,
                    text: label(index),
                })
                .collect();
            axis_labels = (0..5)
                .map(|index| SwagChartTick {
                    position: index as f32 / 4.0 * width,
                    text: tick_text((minimum as f64 + range * index as f64 / 4.0) as f32),
                })
                .collect();
        }
    }
    SwagChartGeometry {
        shapes: widget_model(shapes),
        samples,
        ticks: widget_model(ticks),
        labels: widget_model(axis_labels),
        count: count as i32,
    }
}

fn initialize_widgets(logic: &WidgetLogic<'_>, window: WindowGetter) {
    use chrono::{Datelike, Timelike};
    let chart_sequence = std::cell::Cell::new(0i32);
    logic.on_allocate_chart(move || {
        let id = chart_sequence.get().wrapping_add(1).max(1);
        chart_sequence.set(id);
        id
    });
    let charts =
        std::cell::RefCell::new(std::collections::HashMap::<i32, std::rc::Weak<ChartCache>>::new());
    logic.on_chart(move |series, data, labels, options| {
        if options.performance_mode == PerformanceMode::SuperPerformance
            && options.cache_id > 0
            && options.kind != ChartKind::Donut
        {
            let mut charts = charts.borrow_mut();
            charts.retain(|_, cache| cache.strong_count() > 0);
            let cache = charts
                .get(&options.cache_id)
                .and_then(std::rc::Weak::upgrade)
                .unwrap_or_else(|| {
                    std::rc::Rc::new(ChartCache {
                        series: Default::default(),
                        labels: std::cell::RefCell::new(ChartSource::new(labels.clone())),
                    })
                });
            charts.insert(options.cache_id, std::rc::Rc::downgrade(&cache));
            drop(charts);
            chart_geometry_cached(series, data, labels, options, Some(cache))
        } else {
            chart_geometry(series, data, labels, options)
        }
    });
    logic.on_chart_index(|points, turn| {
        points
            .iter()
            .find(|point| turn >= point.start && turn < point.end)
            .map_or(-1, |point| point.index)
    });
    let next_context = std::rc::Rc::new(std::cell::Cell::new(0i32));
    logic.on_allocate_context(move || {
        let id = next_context.get().wrapping_add(1).max(1);
        next_context.set(id);
        id
    });
    let pending = std::rc::Rc::new(std::cell::Cell::new(false));
    let attached = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::<
        i32,
        i_slint_core::item_tree::ItemWeak,
    >::new()));
    let weak_logic = logic.as_weak();
    let context_window = window.clone();
    logic.on_attach_context(move || {
        if pending.replace(true) {
            return;
        }
        let pending = pending.clone();
        let attached = attached.clone();
        let window = context_window.clone();
        let weak_logic = weak_logic.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            pending.set(false);
            let (Some(adapter), Some(logic)) = (window(), weak_logic.upgrade()) else {
                return;
            };
            let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
            let Some(tree) = window.try_component() else {
                return;
            };
            let trees = std::iter::once(tree)
                .chain(
                    window
                        .active_popups()
                        .iter()
                        .map(|popup| popup.component.clone()),
                )
                .collect::<Vec<_>>();
            attached
                .borrow_mut()
                .retain(|_, item| item.upgrade().is_some());
            for tree in trees {
                i_slint_core::item_tree::ItemRc::new_root(tree).visit_descendants::<()>(|item| {
                    let Some(native) = item.downcast::<i_slint_core::items::ContextMenu>() else {
                        return std::ops::ControlFlow::Continue(());
                    };
                    let id = item
                        .accessible_string_property(
                            i_slint_core::accessibility::AccessibleStringProperty::Id,
                        )
                        .and_then(|id| {
                            id.strip_prefix("swag-context-")
                                .and_then(|id| id.parse::<i32>().ok())
                        });
                    if let Some(id) = id {
                        if attached.borrow_mut().insert(id, item.downgrade()).is_none() {
                            let weak_logic = logic.as_weak();
                            native.as_pin_ref().show.set_handler(move |(point,)| {
                                if let Some(logic) = weak_logic.upgrade() {
                                    logic.set_context_target(id);
                                    logic.set_context_x(point.x);
                                    logic.set_context_y(point.y);
                                    logic.set_context_sequence(
                                        logic.get_context_sequence().wrapping_add(1),
                                    );
                                }
                            });
                        }
                    }
                    std::ops::ControlFlow::Continue(())
                });
            }
        });
    });
    struct TooltipAnchor {
        item: i_slint_core::item_tree::ItemWeak,
        _tracker: i_slint_core::properties::ChangeTracker,
        timer: std::rc::Rc<slint::Timer>,
        config: String,
        shown: std::rc::Rc<std::cell::Cell<bool>>,
    }
    let tooltip_window = window.clone();
    let anchor_pending = std::rc::Rc::new(std::cell::Cell::new(false));
    let anchor_trackers = std::rc::Rc::new(std::cell::RefCell::new(Vec::<TooltipAnchor>::new()));
    logic.on_prepare_tooltip_anchors(move || {
        if anchor_pending.replace(true) {
            return;
        }
        let (pending, trackers, window) = (
            anchor_pending.clone(),
            anchor_trackers.clone(),
            tooltip_window.clone(),
        );
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            use i_slint_core::accessibility::AccessibleStringProperty;
            use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
            use i_slint_core::items::TooltipArea;
            pending.set(false);
            let Some(adapter) = window() else { return };
            let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
            let Some(tree) = window.try_component() else {
                return;
            };
            trackers
                .borrow_mut()
                .retain(|anchor| anchor.item.upgrade().is_some());
            let trees: Vec<_> = std::iter::once(tree)
                .chain(
                    window
                        .active_popups()
                        .iter()
                        .map(|popup| popup.component.clone()),
                )
                .collect();
            for tree in trees {
                ItemRc::new_root(tree).visit_descendants::<()>(|item| {
                    if item.downcast::<TooltipArea>().is_none() {
                        return std::ops::ControlFlow::Continue(());
                    }
                    let mut parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
                    while let Some(ancestor) = parent {
                        let id = ancestor
                            .accessible_string_property(AccessibleStringProperty::Id)
                            .unwrap_or_default();
                        if let Some(config) = id.strip_prefix("swag-tooltip-anchor:") {
                            let Some((delay, mode)) = config.split_once(':') else {
                                break;
                            };
                            let delay = delay
                                .parse::<f64>()
                                .unwrap_or(500.0)
                                .clamp(0.0, 86_400_000.0)
                                as u64;
                            let freeze = mode == "freeze";
                            let mut trackers = trackers.borrow_mut();
                            let shown = if let Some(index) = trackers
                                .iter()
                                .position(|anchor| anchor.item == item.downgrade())
                            {
                                if trackers[index].config == config {
                                    break;
                                }
                                let previous = trackers.remove(index);
                                previous.timer.stop();
                                previous.shown
                            } else {
                                std::rc::Rc::new(std::cell::Cell::new(false))
                            };
                            let timer = std::rc::Rc::new(slint::Timer::default());
                            let hovered = std::rc::Rc::new(std::cell::Cell::new(false));
                            let tracker = i_slint_core::properties::ChangeTracker::default();
                            tracker.init_delayed(
                                (
                                    item.downgrade(),
                                    timer.clone(),
                                    shown.clone(),
                                    hovered,
                                    std::cell::Cell::new(true),
                                ),
                                |(item, _, _, _, _)| {
                                    let item = item.upgrade()?;
                                    let area = item.downcast::<TooltipArea>()?;
                                    let area = area.as_pin_ref();
                                    Some((area.has_hover(), area.mouse_x(), area.mouse_y()))
                                },
                                move |(item, timer, shown, previous_hover, initializing),
                                      position| {
                                    use i_slint_core::input::MouseEvent;
                                    use i_slint_core::items::Item;
                                    let (Some(item), Some((hovered, _, _))) =
                                        (item.upgrade(), position)
                                    else {
                                        return;
                                    };
                                    let Some(area) = item.downcast::<TooltipArea>() else {
                                        return;
                                    };
                                    let area = area.as_pin_ref();
                                    let previous = previous_hover.replace(*hovered);
                                    let initial = initializing.replace(false);
                                    if !hovered {
                                        timer.stop();
                                        if shown.replace(false) {
                                            area.hide.call(&());
                                        }
                                        return;
                                    }
                                    let Some(adapter) = item.window_adapter() else {
                                        return;
                                    };
                                    area.input_event(
                                        &MouseEvent::Exit,
                                        &adapter,
                                        &item,
                                        &mut Default::default(),
                                    );
                                    area.has_hover.set(true);
                                    if (initial && shown.get()) || (!freeze && previous) {
                                        return;
                                    }
                                    timer.stop();
                                    if shown.replace(false) {
                                        area.hide.call(&());
                                    }
                                    let (item, shown) = (item.downgrade(), shown.clone());
                                    let show = move || {
                                        if let Some(area) = item
                                            .upgrade()
                                            .and_then(|item| item.downcast::<TooltipArea>())
                                        {
                                            if area.as_pin_ref().has_hover() {
                                                area.as_pin_ref().show.call(&());
                                                shown.set(true);
                                            }
                                        }
                                    };
                                    if delay == 0 {
                                        show();
                                    } else {
                                        timer.start(
                                            slint::TimerMode::SingleShot,
                                            std::time::Duration::from_millis(delay),
                                            show,
                                        );
                                    }
                                },
                            );
                            trackers.push(TooltipAnchor {
                                item: item.downgrade(),
                                _tracker: tracker,
                                timer,
                                config: config.to_string(),
                                shown,
                            });
                            break;
                        }
                        parent = ancestor.parent_item(ParentItemTraversalMode::StopAtPopups);
                    }
                    std::ops::ControlFlow::Continue(())
                });
            }
        });
    });
    let pending = std::rc::Rc::new(std::cell::Cell::new(false));
    let tooltip_trackers = std::rc::Rc::new(std::cell::RefCell::new(Vec::<(
        i_slint_core::item_tree::ItemWeak,
        i_slint_core::properties::ChangeTracker,
        std::rc::Rc<std::cell::RefCell<i_slint_core::item_tree::ItemWeak>>,
    )>::new()));
    logic.on_prepare_tooltip(move || {
        if pending.replace(true) {
            return;
        }
        let pending = pending.clone();
        let window = window.clone();
        let tooltip_trackers = tooltip_trackers.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            use i_slint_core::accessibility::AccessibleStringProperty;
            use i_slint_core::item_tree::{ItemRc, ParentItemTraversalMode};
            pending.set(false);
            let Some(adapter) = window() else {
                return;
            };
            let window = i_slint_core::window::WindowInner::from_pub(adapter.window());
            let trees = window
                .active_popups()
                .iter()
                .filter(|popup| {
                    matches!(popup.window_kind, i_slint_core::window::WindowKind::ToolTip)
                })
                .map(|popup| (popup.component.clone(), popup.parent_item.clone()))
                .collect::<Vec<_>>();
            tooltip_trackers
                .borrow_mut()
                .retain(|(item, _, _)| item.upgrade().is_some());
            for (tree, anchor) in trees {
                ItemRc::new_root(tree).visit_descendants::<()>(|item| {
                    let id = item
                        .accessible_string_property(AccessibleStringProperty::Id)
                        .unwrap_or_default();
                    if id == "swag-tooltip-content" || id == "swag-tooltip-content-freeze" {
                        let mut trackers = tooltip_trackers.borrow_mut();
                        if let Some((_, _, content)) =
                            trackers.iter().find(|(item, _, _)| *item == anchor)
                        {
                            content.replace(item.downgrade());
                        } else if anchor.upgrade().is_some_and(|item| {
                            let mut parent =
                                item.parent_item(ParentItemTraversalMode::StopAtPopups);
                            while let Some(ancestor) = parent {
                                if ancestor
                                    .accessible_string_property(AccessibleStringProperty::Id)
                                    .is_some_and(|id| id.starts_with("swag-tooltip-anchor:"))
                                {
                                    return false;
                                }
                                parent =
                                    ancestor.parent_item(ParentItemTraversalMode::StopAtPopups);
                            }
                            item.downcast::<i_slint_core::items::TooltipArea>()
                                .is_some()
                        }) {
                            let content =
                                std::rc::Rc::new(std::cell::RefCell::new(item.downgrade()));
                            let tracker = i_slint_core::properties::ChangeTracker::default();
                            tracker.init(
                                (anchor.clone(), content.clone()),
                                |(anchor, _)| {
                                    let item = anchor.upgrade()?;
                                    let area =
                                        item.downcast::<i_slint_core::items::TooltipArea>()?;
                                    let area = area.as_pin_ref();
                                    Some((area.mouse_x(), area.mouse_y()))
                                },
                                |(anchor, content), position| {
                                    use i_slint_core::input::MouseEvent;
                                    use i_slint_core::items::Item;
                                    let (Some(position), Some(item)) = (position, anchor.upgrade())
                                    else {
                                        return;
                                    };
                                    let Some(adapter) = item.window_adapter() else {
                                        return;
                                    };
                                    let Some(area) =
                                        item.downcast::<i_slint_core::items::TooltipArea>()
                                    else {
                                        return;
                                    };
                                    let area = area.as_pin_ref();
                                    let freeze = content
                                        .borrow()
                                        .upgrade()
                                        .and_then(|item| {
                                            item.accessible_string_property(
                                                AccessibleStringProperty::Id,
                                            )
                                        })
                                        .is_some_and(|id| id == "swag-tooltip-content-freeze");
                                    if !freeze || !area.has_hover() {
                                        return;
                                    }
                                    let mut cursor = Default::default();
                                    area.input_event(
                                        &MouseEvent::Exit,
                                        &adapter,
                                        &item,
                                        &mut cursor,
                                    );
                                    area.input_event_filter_before_children(
                                        &MouseEvent::Moved {
                                            position: i_slint_core::lengths::LogicalPoint::new(
                                                position.0.get(),
                                                position.1.get(),
                                            ),
                                            touch_finger_id: 0,
                                            event_time: None,
                                            history: Default::default(),
                                        },
                                        &adapter,
                                        &item,
                                        &mut cursor,
                                    );
                                },
                            );
                            trackers.push((anchor.clone(), tracker, content));
                        }
                        let mut parent = item.parent_item(ParentItemTraversalMode::StopAtPopups);
                        while let Some(ancestor) = parent {
                            if let Some(rectangle) =
                                ancestor.downcast::<i_slint_core::items::BorderRectangle>()
                            {
                                rectangle.as_pin_ref().background.set(Default::default());
                                rectangle.as_pin_ref().border_color.set(Default::default());
                                break;
                            }
                            if let Some(rectangle) =
                                ancestor.downcast::<i_slint_core::items::BasicBorderRectangle>()
                            {
                                rectangle.as_pin_ref().background.set(Default::default());
                                rectangle.as_pin_ref().border_color.set(Default::default());
                                break;
                            }
                            parent = ancestor.parent_item(ParentItemTraversalMode::StopAtPopups);
                        }
                    }
                    std::ops::ControlFlow::Continue(())
                });
            }
        });
    });
    logic.on_bound_date(bounded_date);
    logic.on_parse_number(|text, fallback, minimum, maximum, step| {
        let value = text
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
            .unwrap_or(fallback);
        normalized_number(value, minimum, maximum, step)
    });
    logic.on_number_label(|value, precision| {
        format!(
            "{:.precision$}",
            if value.is_finite() { value } else { 0.0 },
            precision = precision.clamp(0, 8) as usize
        )
        .into()
    });
    logic.on_next_menu(|items, index, direction| {
        next_selectable(items.row_count(), index, direction, |index| {
            items
                .row_data(index)
                .is_some_and(|item| !item.disabled && !item.separator)
        })
    });
    logic.on_menu_height(|items| {
        12.0 + items
            .iter()
            .map(|item| if item.separator { 9.0 } else { 40.0 })
            .sum::<f32>()
    });
    logic.on_next_list(|items, index, direction| {
        next_selectable(items.row_count(), index, direction, |index| {
            items.row_data(index).is_some_and(|item| !item.disabled)
        })
    });
    logic.on_next_tree(|items, index, direction| {
        next_selectable(items.row_count(), index, direction, |index| {
            items
                .row_data(index)
                .is_some_and(|item| !item.node.disabled)
        })
    });
    logic.on_table_order(|rows, column, ascending| {
        widget_model(table_order(&rows, column, ascending))
    });
    logic.on_tree_rows(|nodes, expanded| {
        widget_model(tree_rows(&nodes, &expanded.iter().collect::<Vec<_>>()))
    });
    logic.on_tree_index(|rows, id| {
        rows.iter()
            .position(|row| row.node.id == id)
            .map_or(-1, |index| index as i32)
    });
    logic.on_contains_id(|ids, id| ids.iter().any(|value| value == id));
    logic.on_toggle_id(|ids, id| {
        let contains = ids.iter().any(|value| value == id);
        let mut seen = std::collections::HashSet::new();
        let mut values: Vec<slint::SharedString> = ids
            .iter()
            .filter(|value| *value != id && seen.insert(value.clone()))
            .collect();
        if !contains {
            values.push(id);
        }
        widget_model(values)
    });
    logic.on_today(|| public_date(chrono::Local::now().date_naive()));
    logic.on_current_time(|| {
        let now = chrono::Local::now();
        SwagTime {
            hour: now.hour() as i32,
            minute: now.minute() as i32,
        }
    });
    logic.on_calendar(|year, month| widget_model(calendar_days(year, month)));
    logic.on_normalize_date(|date| public_date(normalized_date(date)));
    logic.on_date_label(|date| normalized_date(date).format("%d %b %Y").to_string().into());
    logic.on_month_label(|year, month| {
        normalized_date(SwagDate {
            year,
            month,
            day: 1,
        })
        .format("%B %Y")
        .to_string()
        .into()
    });
    logic.on_shift_month(|year, month, delta| {
        let current = normalized_date(SwagDate {
            year,
            month,
            day: 1,
        });
        let total = ((current.year() as i64 - 1) * 12 + current.month0() as i64 + delta as i64)
            .clamp(0, 9999 * 12 - 1);
        SwagDate {
            year: (total / 12 + 1) as i32,
            month: (total % 12 + 1) as i32,
            day: 1,
        }
    });
    logic.on_shift_day(shift_date);
    logic.on_date_allowed(|date, minimum, maximum| {
        chrono::NaiveDate::from_ymd_opt(date.year, date.month as u32, date.day as u32).is_some_and(
            |date| date >= normalized_date(minimum) && date <= normalized_date(maximum),
        )
    });
    logic.on_time_label(|time| {
        format!(
            "{:02}:{:02}",
            time.hour.clamp(0, 23),
            time.minute.clamp(0, 59)
        )
        .into()
    });
}

fn code_character_allowed(character: char, mode: CodeInputMode) -> bool {
    match mode {
        CodeInputMode::Number => character.is_ascii_digit(),
        CodeInputMode::Text => character.is_alphabetic(),
        CodeInputMode::Key => !character.is_control(),
    }
}

fn edit_code(
    cells: &[String],
    index: i32,
    inserted: &str,
    count: i32,
    mode: CodeInputMode,
) -> CodeEdit {
    let count = count.max(0) as usize;
    let mut cells: Vec<String> = (0..count)
        .map(|index| {
            cells
                .get(index)
                .into_iter()
                .flat_map(|cell| cell.chars())
                .filter(|character| code_character_allowed(*character, mode))
                .take(1)
                .collect()
        })
        .collect();
    let mut next_index = if count == 0 {
        -1
    } else {
        index.clamp(0, count as i32 - 1)
    };

    if index >= 0 && (index as usize) < count {
        let index = index as usize;
        if inserted.is_empty() {
            cells[index].clear();
        } else {
            let inserted: Vec<char> = inserted
                .chars()
                .filter(|character| code_character_allowed(*character, mode))
                .take(count - index)
                .collect();
            for (offset, character) in inserted.iter().enumerate() {
                cells[index + offset] = character.to_string();
            }
            next_index = (index + inserted.len()).min(count - 1) as i32;
        }
    }

    CodeEdit {
        value: cells.concat().into(),
        complete: count > 0 && cells.iter().all(|cell| !cell.is_empty()),
        next_index,
        cells: std::rc::Rc::new(slint::VecModel::from(
            cells
                .into_iter()
                .map(slint::SharedString::from)
                .collect::<Vec<_>>(),
        ))
        .into(),
    }
}

fn edit_mask(mask: &str, previous: &str, candidate: &str, cursor: i32, deletion: i32) -> MaskEdit {
    let capacity = mask.chars().filter(|character| *character == 'X').count();
    let mut digits: Vec<char> = candidate
        .chars()
        .filter(char::is_ascii_digit)
        .take(capacity)
        .collect();
    let mut cursor_byte = if cursor < 0 {
        candidate.len()
    } else {
        (cursor as usize).min(candidate.len())
    };
    while !candidate.is_char_boundary(cursor_byte) {
        cursor_byte -= 1;
    }
    let mut digits_before_cursor = candidate[..cursor_byte]
        .chars()
        .filter(char::is_ascii_digit)
        .count()
        .min(digits.len());
    let previous_digits: Vec<char> = previous
        .chars()
        .filter(char::is_ascii_digit)
        .take(capacity)
        .collect();

    if previous != candidate && previous_digits == digits {
        if deletion < 0 && digits_before_cursor > 0 {
            digits_before_cursor -= 1;
            digits.remove(digits_before_cursor);
        } else if deletion > 0 && digits_before_cursor < digits.len() {
            digits.remove(digits_before_cursor);
        }
    }

    let mut text = String::new();
    let mut digit_index = 0;
    for character in mask.chars() {
        if digit_index >= digits.len() {
            break;
        }
        if character == 'X' {
            text.push(digits[digit_index]);
            digit_index += 1;
        } else {
            text.push(character);
        }
    }

    let mut formatted_cursor = 0;
    let mut digits_seen = 0;
    for (offset, character) in text.char_indices() {
        if digits_seen >= digits_before_cursor {
            break;
        }
        formatted_cursor = offset + character.len_utf8();
        if character.is_ascii_digit() {
            digits_seen += 1;
        }
    }
    if cursor < 0 {
        formatted_cursor = text.len();
    }

    MaskEdit {
        complete: capacity > 0 && digits.len() == capacity,
        value: digits.into_iter().collect::<String>().into(),
        text: text.into(),
        cursor: formatted_cursor as i32,
    }
}

fn initialize_input(logic: &InputLogic<'_>) {
    logic.on_edit_code(|cells, index, inserted, count, mode| {
        let cells: Vec<String> = cells.iter().map(|cell| cell.to_string()).collect();
        edit_code(&cells, index, &inserted, count, mode)
    });
    logic.on_edit_mask(|mask, previous, candidate, cursor, deletion| {
        edit_mask(&mask, &previous, &candidate, cursor, deletion)
    });
    logic.on_selection_position(|indices, index| {
        indices
            .iter()
            .position(|value| value == index)
            .map_or(-1, |position| position as i32)
    });
    logic.on_selection_indices(|options, values| {
        let selected: std::collections::HashSet<_> = values.iter().collect();
        widget_model(
            options
                .iter()
                .enumerate()
                .filter_map(|(index, value)| selected.contains(&value).then_some(index as i32))
                .collect(),
        )
    });
    logic.on_selection_values(|options, indices| {
        let mut values = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for index in indices.iter() {
            if index >= 0
                && seen.insert(index)
                && let Some(value) = options.row_data(index as usize)
            {
                values.push(value);
            }
        }
        std::rc::Rc::new(slint::VecModel::from(values)).into()
    });
    logic.on_toggle_selection(|indices, index, count| {
        let indices: Vec<i32> = indices.iter().collect();
        std::rc::Rc::new(slint::VecModel::from(toggle_selection(
            &indices, index, count,
        )))
        .into()
    });
    logic.set_ready(true);
}

fn toggle_selection(indices: &[i32], index: i32, count: i32) -> Vec<i32> {
    let selected = indices.contains(&index);
    let mut seen = std::collections::HashSet::new();
    let mut result: Vec<i32> = indices
        .iter()
        .copied()
        .filter(|value| *value >= 0 && *value < count && *value != index && seen.insert(*value))
        .collect();
    if !selected && index >= 0 && index < count {
        result.push(index);
    }
    result
}

#[cfg(feature = "files")]
fn file_model(paths: Vec<std::path::PathBuf>) -> slint::ModelRc<slint::SharedString> {
    let mut seen = std::collections::HashSet::new();
    let files: Vec<slint::SharedString> = paths
        .into_iter()
        .filter(|path| !path.as_os_str().is_empty() && seen.insert(path.clone()))
        .map(|path| path.to_string_lossy().into_owned().into())
        .collect();
    std::rc::Rc::new(slint::VecModel::from(files)).into()
}

#[cfg(feature = "files")]
fn file_label(files: &slint::ModelRc<slint::SharedString>) -> slint::SharedString {
    match files.row_count() {
        0 => "".into(),
        1 => {
            let path = files.row_data(0).unwrap_or_default();
            path.rsplit(['/', '\\'])
                .find(|part| !part.is_empty())
                .unwrap_or(path.as_str())
                .into()
        }
        count => format!("{count} files selected").into(),
    }
}

#[cfg(feature = "files")]
fn file_drag_position(
    window: &slint::Window,
    fallback: slint::LogicalPosition,
) -> slint::LogicalPosition {
    #[cfg(windows)]
    {
        use slint::winit_030::WinitWindowAccessor;
        let mut point = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut point) } != 0 {
            if let Some(position) = window
                .with_winit_window(|native| {
                    native.inner_position().ok().map(|origin| {
                        slint::LogicalPosition::new(
                            ((point.x - origin.x) as f64 / native.scale_factor()) as f32,
                            ((point.y - origin.y) as f64 / native.scale_factor()) as f32,
                        )
                    })
                })
                .flatten()
            {
                return position;
            }
        }
    }
    #[cfg(not(windows))]
    let _ = window;
    fallback
}

type WindowGetter =
    std::rc::Rc<dyn Fn() -> Option<std::rc::Rc<dyn slint::platform::WindowAdapter>>>;

#[cfg(feature = "files")]
fn initialize_file_drop(
    adapter: &std::rc::Rc<dyn slint::platform::WindowAdapter>,
    logic: &FileLogic<'_>,
) {
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};

    struct FileDragState {
        position: slint::LogicalPosition,
        drop_position: slint::LogicalPosition,
        files: Vec<std::path::PathBuf>,
    }

    let state = std::rc::Rc::new(std::cell::RefCell::new(FileDragState {
        position: slint::LogicalPosition::new(-1.0, -1.0),
        drop_position: slint::LogicalPosition::new(-1.0, -1.0),
        files: Vec::new(),
    }));
    let hover_timer = std::rc::Rc::new(slint::Timer::default());
    let drop_timer = std::rc::Rc::new(slint::Timer::default());
    let weak_adapter = std::rc::Rc::downgrade(adapter);
    let weak_logic = logic.as_weak();
    adapter
        .window()
        .on_winit_window_event(move |window, event| {
            let Some(logic) = weak_logic.upgrade() else {
                return EventResult::Propagate;
            };
            match event {
                WindowEvent::CursorMoved { position, .. } => {
                    let scale = window.scale_factor() as f64;
                    let position = slint::LogicalPosition::new(
                        (position.x / scale) as f32,
                        (position.y / scale) as f32,
                    );
                    state.borrow_mut().position = position;
                    if logic.get_external_drag() {
                        logic.set_drag_x(position.x);
                        logic.set_drag_y(position.y);
                    }
                }
                WindowEvent::HoveredFile(_) => {
                    let position = file_drag_position(window, state.borrow().position);
                    logic.set_drag_x(position.x);
                    logic.set_drag_y(position.y);
                    logic.set_external_drag(true);
                    let weak_adapter = weak_adapter.clone();
                    let weak_logic = logic.as_weak();
                    let state = state.clone();
                    hover_timer.start(
                        slint::TimerMode::Repeated,
                        std::time::Duration::from_millis(40),
                        move || {
                            if let (Some(adapter), Some(logic)) =
                                (weak_adapter.upgrade(), weak_logic.upgrade())
                            {
                                let position =
                                    file_drag_position(adapter.window(), state.borrow().position);
                                logic.set_drag_x(position.x);
                                logic.set_drag_y(position.y);
                            }
                        },
                    );
                }
                WindowEvent::HoveredFileCancelled => {
                    hover_timer.stop();
                    logic.set_external_drag(false);
                }
                WindowEvent::DroppedFile(path) => {
                    let position = file_drag_position(window, state.borrow().position);
                    {
                        let mut state = state.borrow_mut();
                        if state.files.is_empty() {
                            state.drop_position = position;
                        }
                        state.files.push(path.clone());
                    }
                    hover_timer.stop();
                    logic.set_external_drag(false);
                    let state = state.clone();
                    let weak_logic = logic.as_weak();
                    drop_timer.start(
                        slint::TimerMode::SingleShot,
                        std::time::Duration::from_millis(40),
                        move || {
                            if let Some(logic) = weak_logic.upgrade() {
                                let mut state = state.borrow_mut();
                                let paths = std::mem::take(&mut state.files);
                                logic.set_drop_x(state.drop_position.x);
                                logic.set_drop_y(state.drop_position.y);
                                logic.set_dropped_files(file_model(paths));
                                logic.set_drop_sequence(logic.get_drop_sequence().wrapping_add(1));
                            }
                        },
                    );
                }
                _ => {}
            }
            EventResult::Propagate
        });
}

#[cfg(feature = "files")]
fn initialize_files(logic: &FileLogic<'_>, window: WindowGetter) {
    logic.on_has_files(|data| data.has_file_paths());
    logic.on_paths(|data| {
        file_model(
            data.file_paths()
                .map(|paths| paths.map(std::path::Path::to_path_buf).collect())
                .unwrap_or_default(),
        )
    });
    logic.on_label(|files| file_label(&files));
    let attached = std::rc::Rc::new(std::cell::Cell::new(false));
    let weak_logic = logic.as_weak();
    let drag_window = window.clone();
    logic.on_attach(move || {
        if attached.replace(true) {
            return;
        }
        let weak_logic = weak_logic.clone();
        let window = drag_window.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let (Some(adapter), Some(logic)) = (window(), weak_logic.upgrade()) {
                initialize_file_drop(&adapter, &logic);
            }
        });
    });
    let next_request = std::rc::Rc::new(std::cell::Cell::new(0i32));
    let weak_logic = logic.as_weak();
    logic.on_pick(move |multiple| {
        let (Some(adapter), Some(logic)) = (window(), weak_logic.upgrade()) else {
            return -1;
        };
        if logic.get_busy() {
            return -1;
        }
        let request = next_request.get().wrapping_add(1).max(1);
        next_request.set(request);
        logic.set_busy(true);
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(&adapter.window().window_handle())
            .set_title(if multiple {
                "Choose files"
            } else {
                "Choose file"
            });
        let weak_logic = logic.as_weak();
        let task = slint::spawn_local(async move {
            let handles = if multiple {
                dialog.pick_files().await.unwrap_or_default()
            } else {
                dialog.pick_file().await.into_iter().collect()
            };
            let paths = handles
                .into_iter()
                .map(|file| file.path().to_path_buf())
                .collect();
            if let Some(logic) = weak_logic.upgrade() {
                logic.set_result(file_model(paths));
                logic.set_completed_request(request);
                logic.set_busy(false);
            }
        });
        if task.is_err() {
            logic.set_busy(false);
            return -1;
        }
        request
    });
}

fn code_language(language: &str) -> &'static str {
    match language.trim().to_ascii_lowercase().as_str() {
        "rust" | "rs" => "rust",
        "slint" => "slint",
        "json" => "json",
        "css" => "css",
        "html" | "htm" => "html",
        "javascript" | "js" => "javascript",
        "typescript" | "ts" => "typescript",
        "jsx" | "tsx" => "tsx",
        "cpp" | "c++" | "cxx" => "cpp",
        "go" | "golang" => "go",
        _ => "text",
    }
}

fn code_tokens(code: &str, language: &str) -> Vec<(String, &'static str)> {
    struct Expression {
        depth: usize,
        tag: bool,
        closing: bool,
        jsx_depth: usize,
    }

    let language = code_language(language);
    let keywords: &[&str] = match language {
        "rust" => &[
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
            "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
            "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
            "trait", "true", "type", "unsafe", "use", "where", "while",
        ],
        "slint" => &[
            "animate",
            "as",
            "callback",
            "changed",
            "component",
            "export",
            "false",
            "for",
            "function",
            "global",
            "if",
            "import",
            "in",
            "in-out",
            "inherits",
            "out",
            "private",
            "property",
            "public",
            "return",
            "root",
            "self",
            "states",
            "true",
        ],
        "json" => &["true", "false", "null"],
        "javascript" | "typescript" | "tsx" => &[
            "abstract",
            "any",
            "as",
            "async",
            "await",
            "boolean",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "constructor",
            "continue",
            "debugger",
            "declare",
            "default",
            "delete",
            "do",
            "else",
            "enum",
            "export",
            "extends",
            "false",
            "finally",
            "for",
            "from",
            "function",
            "get",
            "if",
            "implements",
            "import",
            "in",
            "infer",
            "instanceof",
            "interface",
            "is",
            "keyof",
            "let",
            "namespace",
            "never",
            "new",
            "null",
            "number",
            "of",
            "private",
            "protected",
            "public",
            "readonly",
            "return",
            "satisfies",
            "set",
            "static",
            "string",
            "super",
            "switch",
            "symbol",
            "this",
            "throw",
            "true",
            "try",
            "type",
            "typeof",
            "undefined",
            "unknown",
            "var",
            "void",
            "while",
            "yield",
        ],
        "cpp" => &[
            "alignas",
            "alignof",
            "auto",
            "bool",
            "break",
            "case",
            "catch",
            "char",
            "class",
            "concept",
            "const",
            "consteval",
            "constexpr",
            "constinit",
            "continue",
            "co_await",
            "co_return",
            "co_yield",
            "decltype",
            "default",
            "delete",
            "do",
            "double",
            "else",
            "enum",
            "explicit",
            "export",
            "extern",
            "false",
            "float",
            "for",
            "friend",
            "if",
            "inline",
            "int",
            "long",
            "mutable",
            "namespace",
            "new",
            "noexcept",
            "nullptr",
            "operator",
            "private",
            "protected",
            "public",
            "requires",
            "return",
            "short",
            "signed",
            "sizeof",
            "static",
            "static_assert",
            "struct",
            "switch",
            "template",
            "this",
            "thread_local",
            "throw",
            "true",
            "try",
            "typedef",
            "typename",
            "union",
            "unsigned",
            "using",
            "virtual",
            "void",
            "volatile",
            "while",
        ],
        "go" => &[
            "bool",
            "break",
            "byte",
            "case",
            "chan",
            "complex64",
            "complex128",
            "const",
            "continue",
            "default",
            "defer",
            "else",
            "error",
            "fallthrough",
            "false",
            "float32",
            "float64",
            "for",
            "func",
            "go",
            "goto",
            "if",
            "import",
            "int",
            "int8",
            "int16",
            "int32",
            "int64",
            "interface",
            "map",
            "nil",
            "package",
            "range",
            "return",
            "rune",
            "select",
            "string",
            "struct",
            "switch",
            "true",
            "type",
            "uint",
            "uint8",
            "uint16",
            "uint32",
            "uint64",
            "uintptr",
            "var",
        ],
        "css" => &["important", "inherit", "initial", "revert", "unset"],
        "html" => &[],
        _ => return vec![(code.into(), "")],
    };
    let chars: Vec<char> = code.chars().collect();
    let mut tokens: Vec<(String, &'static str)> = Vec::new();
    let mut index = 0;
    let mut in_tag = false;
    let mut expect_tag = false;
    let mut closing_tag = false;
    let mut tag_name = String::new();
    let mut embedded: Option<&str> = None;
    let mut jsx_depth = 0usize;
    let mut expressions: Vec<Expression> = Vec::new();
    let mut css_depth = 0usize;
    let mut css_value = false;
    let mut cpp_include = false;

    while index < chars.len() {
        if let Some(inner_language) = embedded.take() {
            let closing: Vec<char> = if inner_language == "css" {
                "</style"
            } else {
                "</script"
            }
            .chars()
            .collect();
            let end = (index..chars.len())
                .find(|position| {
                    chars
                        .get(*position..*position + closing.len())
                        .is_some_and(|part| {
                            part.iter()
                                .zip(&closing)
                                .all(|(left, right)| left.eq_ignore_ascii_case(right))
                        })
                        && chars
                            .get(*position + closing.len())
                            .is_none_or(|character| {
                                character.is_whitespace() || matches!(character, '>' | '/')
                            })
                })
                .unwrap_or(chars.len());
            let inner: String = chars[index..end].iter().collect();
            tokens.extend(code_tokens(&inner, inner_language));
            index = end;
            if index == chars.len() {
                break;
            }
        }

        let start = index;
        let character = chars[index];
        index += 1;
        let mut color = "";
        let markup = matches!(language, "html" | "tsx");
        let jsx_text = language == "tsx"
            && jsx_depth
                > expressions
                    .last()
                    .map_or(0, |expression| expression.jsx_depth);

        let mut tag_context = true;
        if language == "tsx" && character == '<' && !jsx_text && !in_tag {
            if let Some(previous) = chars[..start]
                .iter()
                .rposition(|character| !character.is_whitespace())
            {
                let mut word_start = previous;
                while word_start > 0
                    && (chars[word_start - 1].is_alphanumeric() || chars[word_start - 1] == '_')
                {
                    word_start -= 1;
                }
                let word = &chars[word_start..=previous];
                tag_context = matches!(
                    chars[previous],
                    '=' | '(' | '[' | '{' | ',' | ':' | '?' | ';' | '>' | '&' | '|'
                ) || word == ['r', 'e', 't', 'u', 'r', 'n']
                    || word == ['y', 'i', 'e', 'l', 'd'];
            }
            let mut after_name = index;
            while after_name < chars.len()
                && (chars[after_name].is_alphanumeric()
                    || matches!(chars[after_name], '_' | '.' | ':' | '-'))
            {
                after_name += 1;
            }
            while after_name < chars.len() && chars[after_name].is_whitespace() {
                after_name += 1;
            }
            if chars.get(after_name) == Some(&',')
                || chars[after_name..].starts_with(&['e', 'x', 't', 'e', 'n', 'd', 's'])
            {
                tag_context = false;
            }
        }

        if markup && character == '<' && chars[index..].starts_with(&['!', '-', '-']) {
            index += 3;
            while index < chars.len() && !chars[index..].starts_with(&['-', '-', '>']) {
                index += 1;
            }
            index = (index + 3).min(chars.len());
            color = "#858181";
        } else if markup
            && character == '<'
            && tag_context
            && chars.get(index).is_some_and(|next| {
                next.is_alphabetic()
                    || matches!(next, '!' | '>')
                    || (*next == '/'
                        && chars
                            .get(index + 1)
                            .is_some_and(|next| next.is_alphabetic() || *next == '>'))
            })
        {
            in_tag = true;
            expect_tag = true;
            closing_tag = chars.get(index) == Some(&'/');
            tag_name.clear();
            color = "#a6a3a3";
        } else if in_tag && character == '>' {
            let self_closing = chars.get(start.wrapping_sub(1)) == Some(&'/');
            if language == "tsx" {
                if closing_tag {
                    jsx_depth = jsx_depth.saturating_sub(1);
                } else if !self_closing {
                    jsx_depth += 1;
                }
            } else if !closing_tag && !self_closing {
                embedded = match tag_name.as_str() {
                    "script" => Some("javascript"),
                    "style" => Some("css"),
                    _ => None,
                };
            }
            in_tag = false;
            expect_tag = false;
            color = "#a6a3a3";
        } else if language == "tsx" && character == '{' {
            if in_tag || jsx_text {
                expressions.push(Expression {
                    depth: 1,
                    tag: in_tag,
                    closing: closing_tag,
                    jsx_depth,
                });
                in_tag = false;
            } else if let Some(expression) = expressions.last_mut() {
                expression.depth += 1;
            }
        } else if language == "tsx" && character == '}' && !expressions.is_empty() {
            let expression = expressions.last_mut().unwrap();
            expression.depth -= 1;
            if expression.depth == 0 {
                let expression = expressions.pop().unwrap();
                in_tag = expression.tag;
                closing_tag = expression.closing;
                expect_tag = false;
            }
        } else if !in_tag && (language == "html" || jsx_text) {
            while index < chars.len()
                && chars[index] != '<'
                && !(language == "tsx" && chars[index] == '{')
            {
                index += 1;
            }
        } else if !matches!(language, "json" | "css")
            && character == '/'
            && chars.get(index) == Some(&'/')
        {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            color = "#858181";
        } else if language != "json" && character == '/' && chars.get(index) == Some(&'*') {
            index += 1;
            let mut depth = 1;
            while index < chars.len() && depth > 0 {
                if matches!(language, "rust" | "slint") && chars[index..].starts_with(&['/', '*']) {
                    depth += 1;
                    index += 2;
                } else if chars[index..].starts_with(&['*', '/']) {
                    depth -= 1;
                    index += 2;
                } else {
                    index += 1;
                }
            }
            color = "#858181";
        } else if language == "cpp" && character == 'R' && chars.get(index) == Some(&'"') {
            let delimiter_start = index + 1;
            let opening = (delimiter_start..chars.len())
                .take(17)
                .find(|position| chars[*position] == '(');
            if let Some(opening) = opening {
                let mut closing = vec![')'];
                closing.extend_from_slice(&chars[delimiter_start..opening]);
                closing.push('"');
                index = opening + 1;
                while index < chars.len() && !chars[index..].starts_with(&closing) {
                    index += 1;
                }
                index = (index + closing.len()).min(chars.len());
            } else {
                index = chars.len();
            }
            color = "#b4d995";
        } else if character == '"'
            || (character == '\''
                && matches!(
                    language,
                    "css" | "html" | "javascript" | "typescript" | "tsx" | "cpp" | "go"
                ))
            || (character == '\u{60}'
                && matches!(language, "javascript" | "typescript" | "tsx" | "go"))
        {
            let raw = language == "go" && character == '\u{60}';
            while index < chars.len() {
                let next = chars[index];
                index += 1;
                if next == '\\' && !raw {
                    index = (index + 1).min(chars.len());
                } else if next == character {
                    break;
                }
            }
            color = "#b4d995";
        } else if language == "cpp" && character == '#' {
            while index < chars.len() && matches!(chars[index], ' ' | '\t') {
                index += 1;
            }
            while index < chars.len() && chars[index].is_ascii_alphabetic() {
                index += 1;
            }
            cpp_include = chars[start..index]
                .iter()
                .collect::<String>()
                .replace(' ', "")
                .replace('\t', "")
                == "#include";
            color = "#c6a0f6";
        } else if language == "cpp" && cpp_include && character == '<' {
            while index < chars.len() && chars[index] != '>' && chars[index] != '\n' {
                index += 1;
            }
            if chars.get(index) == Some(&'>') {
                index += 1;
            }
            cpp_include = false;
            color = "#b4d995";
        } else if language == "css"
            && matches!(character, '.' | '#' | '@')
            && (character != '.' || !chars.get(index).is_some_and(char::is_ascii_digit))
            && chars
                .get(index)
                .is_some_and(|next| next.is_alphanumeric() || matches!(next, '_' | '-'))
        {
            while index < chars.len()
                && (chars[index].is_alphanumeric() || matches!(chars[index], '_' | '-'))
            {
                index += 1;
            }
            color = if character == '@' {
                "#c6a0f6"
            } else if character == '#' && css_value {
                "#e7bb70"
            } else {
                "#8cb7ff"
            };
        } else if character.is_ascii_digit()
            || (language == "css"
                && character == '.'
                && chars.get(index).is_some_and(char::is_ascii_digit))
        {
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || matches!(chars[index], '_' | '.'))
            {
                index += 1;
            }
            if language == "css" && chars.get(index) == Some(&'%') {
                index += 1;
            }
            color = "#e7bb70";
        } else if character.is_alphabetic()
            || character == '_'
            || (matches!(language, "javascript" | "typescript" | "tsx") && character == '$')
            || (language == "css"
                && character == '-'
                && chars
                    .get(index)
                    .is_some_and(|next| next.is_alphabetic() || *next == '-'))
        {
            while index < chars.len()
                && (chars[index].is_alphanumeric()
                    || chars[index] == '_'
                    || (matches!(language, "slint" | "css") && chars[index] == '-')
                    || (in_tag && matches!(chars[index], '-' | ':' | '.'))
                    || (matches!(language, "javascript" | "typescript" | "tsx")
                        && chars[index] == '$'))
            {
                index += 1;
            }
            let word: String = chars[start..index].iter().collect();
            let next = chars[index..]
                .iter()
                .find(|character| !character.is_whitespace());
            if in_tag {
                color = if expect_tag { "#7bcac4" } else { "#8cb7ff" };
                if expect_tag {
                    tag_name = word.to_ascii_lowercase();
                    expect_tag = false;
                }
            } else if keywords.contains(&word.as_str()) {
                color = "#c6a0f6";
            } else if language == "css" && css_depth > 0 && !css_value && next == Some(&':') {
                color = "#7bcac4";
            } else if language == "css" && word.starts_with("--") {
                color = "#7bcac4";
            } else if language != "json" {
                if matches!(next, Some('(' | '!')) {
                    color = "#8cb7ff";
                } else if character.is_uppercase() {
                    color = "#7bcac4";
                } else if language == "css" && css_depth == 0 {
                    color = "#8cb7ff";
                }
            }
        }

        if language == "css" {
            match character {
                '{' => {
                    css_depth += 1;
                    css_value = false;
                }
                '}' => {
                    css_depth = css_depth.saturating_sub(1);
                    css_value = false;
                }
                ':' if css_depth > 0 => css_value = true,
                ';' => css_value = false,
                _ => {}
            }
        }
        if character == '\n' {
            cpp_include = false;
        }
        if let Some((text, previous_color)) = tokens.last_mut()
            && *previous_color == color
        {
            text.extend(chars[start..index].iter().copied());
        } else {
            tokens.push((chars[start..index].iter().collect(), color));
        }
    }
    tokens
}
fn highlight_code(code: &str, language: &str) -> slint::StyledText {
    use std::fmt::Write;

    if code.is_empty() || code_language(language) == "text" {
        return slint::StyledText::from_plain_text(code);
    }

    let mut markup = String::new();
    for (text, color) in code_tokens(code, language) {
        if !color.is_empty() {
            let _ = write!(markup, "<font color=\"{color}\">");
        }
        for character in text.chars() {
            if character.is_ascii_punctuation() || character.is_whitespace() {
                let _ = write!(markup, "&#{};", character as u32);
            } else {
                markup.push(character);
            }
        }
        if !color.is_empty() {
            markup.push_str("</font>");
        }
    }
    slint::StyledText::from_markdown(&markup)
        .unwrap_or_else(|_| slint::StyledText::from_plain_text(code))
}

fn initialize_code(logic: &CodeLogic<'_>) {
    logic.on_highlight(|code, language| highlight_code(&code, &language));
    logic.set_ready(true);
}

#[cfg(test)]
mod tests {
    use super::{
        CodeInputMode, code_language, code_tokens, edit_code, edit_mask, highlight_code,
        toggle_selection,
    };
    #[cfg(feature = "files")]
    use super::{file_label, file_model};
    use slint::Model;

    #[test]
    fn incremental_charts_read_changed_rows_and_preserve_exact_geometry() {
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };
        struct Counted {
            source: Rc<slint::VecModel<f32>>,
            reads: Cell<usize>,
        }
        impl slint::Model for Counted {
            type Data = f32;
            fn row_count(&self) -> usize {
                self.source.row_count()
            }
            fn row_data(&self, row: usize) -> Option<f32> {
                self.reads.set(self.reads.get() + 1);
                self.source.row_data(row)
            }
            fn model_tracker(&self) -> &dyn slint::ModelTracker {
                self.source.model_tracker()
            }
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
        let values = Rc::new(slint::VecModel::from(
            (0..100_000)
                .map(|index| (index as f32 * 0.01).sin())
                .collect::<Vec<_>>(),
        ));
        let counted = Rc::new(Counted {
            source: values.clone(),
            reads: Cell::new(0),
        });
        let data: slint::ModelRc<f32> = counted.clone().into();
        let labels = Rc::new(slint::VecModel::from(Vec::<slint::SharedString>::new()));
        let cache = Rc::new(super::ChartCache {
            series: Default::default(),
            labels: RefCell::new(super::ChartSource::new(labels.clone().into())),
        });
        let options = super::SwagChartOptions {
            width: 700.0,
            height: 240.0,
            auto_range: true,
            smooth: true,
            downsample: true,
            performance_mode: super::PerformanceMode::SuperPerformance,
            ..Default::default()
        };
        let mut current = super::chart_geometry_cached(
            Default::default(),
            data.clone(),
            labels.clone().into(),
            options.clone(),
            Some(cache.clone()),
        );
        let original = current.clone();
        let original_value = original.samples.row_data(50_001).unwrap().value;
        for (row, value) in [
            (50_001, 100.0),
            (50_002, -100.0),
            (80, 0.25),
            (70_000, f32::NAN),
            (70_000, 0.25),
        ] {
            values.set_row_data(row, value);
            counted.reads.set(0);
            current = super::chart_geometry_cached(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options.clone(),
                Some(cache.clone()),
            );
            assert_eq!(counted.reads.get(), 1);
            let full = super::chart_geometry(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options.clone(),
            );
            assert_eq!(
                current.shapes.row_data(0).unwrap().line,
                full.shapes.row_data(0).unwrap().line
            );
            assert_eq!(
                current.shapes.row_data(0).unwrap().area,
                full.shapes.row_data(0).unwrap().area
            );
        }
        assert_eq!(
            original.samples.row_data(50_001).unwrap().value,
            original_value
        );
        for append in [true, false] {
            if append {
                values.push(12.0);
            } else {
                values.remove(20);
            }
            current = super::chart_geometry_cached(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options.clone(),
                Some(cache.clone()),
            );
            let full = super::chart_geometry(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options.clone(),
            );
            assert_eq!(
                current.shapes.row_data(0).unwrap().line,
                full.shapes.row_data(0).unwrap().line
            );
        }
        labels.set_vec(
            (0..100_000)
                .map(|index| format!("Point {index}").into())
                .collect::<Vec<_>>(),
        );
        current = super::chart_geometry_cached(
            Default::default(),
            data.clone(),
            labels.clone().into(),
            options.clone(),
            Some(cache.clone()),
        );
        let old_labels = current.clone();
        labels.set_row_data(500, "Changed".into());
        for kind in [
            super::ChartKind::Line,
            super::ChartKind::Area,
            super::ChartKind::Step,
            super::ChartKind::Steam,
            super::ChartKind::Bars,
            super::ChartKind::HorizontalBars,
            super::ChartKind::Scatter,
        ] {
            let options = super::SwagChartOptions {
                kind,
                width: 400.0,
                ..options.clone()
            };
            current = super::chart_geometry_cached(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options.clone(),
                Some(cache.clone()),
            );
            let full = super::chart_geometry(
                Default::default(),
                data.clone(),
                labels.clone().into(),
                options,
            );
            assert_eq!(
                current.shapes.row_data(0).unwrap().line,
                full.shapes.row_data(0).unwrap().line
            );
            assert_eq!(
                current.shapes.row_data(0).unwrap().area,
                full.shapes.row_data(0).unwrap().area
            );
            assert_eq!(current.samples.row_data(500).unwrap().label, "Changed");
        }
        assert_eq!(old_labels.samples.row_data(500).unwrap().label, "Point 500");
        let weak = Rc::downgrade(&cache);
        drop(cache);
        drop(current);
        drop(original);
        drop(old_labels);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn super_performance_matches_all_chart_styles_and_keeps_snapshots_stable() {
        use super::{
            ChartKind, ChartSamples, PerformanceMode, SwagChartOptions, SwagChartSeries,
            chart_geometry,
        };
        use std::rc::Rc;
        let values = Rc::new(slint::VecModel::from(vec![2.0, -5.0, f32::NAN, 20.0, 8.0]));
        let labels = Rc::new(slint::VecModel::from(vec![
            "A".into(),
            "B".into(),
            "C".into(),
            "D".into(),
            "E".into(),
        ]));
        let series: slint::ModelRc<SwagChartSeries> = [
            SwagChartSeries {
                values: values.clone().into(),
                ..Default::default()
            },
            SwagChartSeries {
                values: [4.0, 9.0, -2.0].into(),
                ..Default::default()
            },
        ]
        .into();
        for kind in [
            ChartKind::Line,
            ChartKind::Area,
            ChartKind::Step,
            ChartKind::Steam,
            ChartKind::Bars,
            ChartKind::HorizontalBars,
            ChartKind::Scatter,
            ChartKind::Donut,
        ] {
            let options = SwagChartOptions {
                width: 400.0,
                height: 200.0,
                kind,
                auto_range: true,
                include_zero: true,
                downsample: true,
                smooth: true,
                ..Default::default()
            };
            let normal = chart_geometry(
                series.clone(),
                Default::default(),
                labels.clone().into(),
                options.clone(),
            );
            let fast = chart_geometry(
                series.clone(),
                Default::default(),
                labels.clone().into(),
                SwagChartOptions {
                    performance_mode: PerformanceMode::SuperPerformance,
                    ..options
                },
            );
            assert_eq!(normal.count, fast.count);
            for (normal, fast) in normal.shapes.iter().zip(fast.shapes.iter()) {
                assert_eq!(normal.line, fast.line);
                assert_eq!(normal.area, fast.area);
                assert_eq!(normal.tint, fast.tint);
                assert_eq!(normal.points.row_count(), fast.points.row_count());
                for index in 0..normal.points.row_count() {
                    assert_eq!(normal.points.row_data(index), fast.points.row_data(index));
                }
                assert_eq!(
                    fast.points.as_any().is::<ChartSamples>(),
                    kind != ChartKind::Donut
                );
            }
        }
        let options = SwagChartOptions {
            width: 400.0,
            height: 200.0,
            auto_range: true,
            performance_mode: PerformanceMode::SuperPerformance,
            ..Default::default()
        };
        let old = chart_geometry(
            series.clone(),
            Default::default(),
            labels.clone().into(),
            options.clone(),
        );
        values.set_row_data(0, 50.0);
        labels.set_row_data(0, "Updated".into());
        assert_eq!(old.samples.row_data(0).unwrap().value, 2.0);
        assert_eq!(old.samples.row_data(0).unwrap().label, "A");
        let updated = chart_geometry(series, Default::default(), labels.into(), options);
        assert_eq!(updated.samples.row_data(0).unwrap().value, 50.0);
        assert_eq!(updated.samples.row_data(0).unwrap().label, "Updated");
        assert!(std::ptr::eq(
            updated.samples.as_any(),
            updated.shapes.row_data(0).unwrap().points.as_any()
        ));
    }

    #[test]
    fn super_performance_preserves_dense_paths_gaps_and_exact_lookup() {
        use super::{ChartKind, ChartSamples, PerformanceMode, SwagChartOptions, chart_geometry};
        let mut values: Vec<_> = (0..100_000)
            .map(|index| (index as f32 * 0.01).sin())
            .collect();
        values[50_001] = 100.0;
        values[50_002] = -100.0;
        values[70_000] = f32::NAN;
        let data = super::widget_model(values);
        for kind in [ChartKind::Line, ChartKind::Area, ChartKind::Step] {
            let options = SwagChartOptions {
                width: 700.0,
                height: 240.0,
                auto_range: true,
                kind,
                smooth: true,
                downsample: true,
                ..Default::default()
            };
            let normal = chart_geometry(
                Default::default(),
                data.clone(),
                Default::default(),
                options.clone(),
            );
            let fast = chart_geometry(
                Default::default(),
                data.clone(),
                Default::default(),
                SwagChartOptions {
                    performance_mode: PerformanceMode::SuperPerformance,
                    ..options
                },
            );
            let normal_shape = normal.shapes.row_data(0).unwrap();
            let fast_shape = fast.shapes.row_data(0).unwrap();
            assert_eq!(normal_shape.line, fast_shape.line);
            assert_eq!(normal_shape.area, fast_shape.area);
            assert_eq!(fast.samples.row_count(), 100_000);
            assert_eq!(fast.samples.row_data(50_001).unwrap().value, 100.0);
            assert_eq!(fast.samples.row_data(50_002).unwrap().value, -100.0);
            assert!(!fast.samples.row_data(70_000).unwrap().valid);
            let model = fast
                .samples
                .as_any()
                .downcast_ref::<ChartSamples>()
                .unwrap();
            assert_eq!(model.values.len(), 100_000);
            assert_eq!(model.labels.len(), 0);
        }
    }

    #[test]
    fn chart_sampling_preserves_extrema_endpoints_and_full_data() {
        use super::{ChartKind, SwagChartOptions, chart_geometry, chart_render_samples};
        let mut values: Vec<_> = (0..100_000)
            .map(|index| (index as f32 * 0.01).sin())
            .collect();
        values[50_001] = 100.0;
        values[50_002] = -100.0;
        let geometry = chart_geometry(
            Default::default(),
            super::widget_model(values),
            Default::default(),
            SwagChartOptions {
                kind: ChartKind::Area,
                width: 700.0,
                height: 240.0,
                auto_range: true,
                smooth: true,
                downsample: true,
                ..Default::default()
            },
        );
        let shape = geometry.shapes.row_data(0).unwrap();
        assert_eq!(geometry.count, 100_000);
        assert_eq!(geometry.samples.row_count(), 100_000);
        assert_eq!(shape.points.row_count(), 100_000);
        assert!(std::ptr::eq(
            geometry.samples.model_tracker(),
            shape.points.model_tracker()
        ));
        assert!(shape.line.matches('C').count() < 2801);
        let original: Vec<_> = geometry.samples.iter().collect();
        let sampled = chart_render_samples(&original, true);
        assert!(sampled.len() <= 2800);
        assert_eq!(sampled.first().unwrap().index, 0);
        assert_eq!(sampled.last().unwrap().index, 99_999);
        assert!(
            sampled
                .iter()
                .any(|point| point.index == 50_001 && point.value == 100.0)
        );
        assert!(
            sampled
                .iter()
                .any(|point| point.index == 50_002 && point.value == -100.0)
        );
        assert!(
            sampled
                .windows(2)
                .all(|points| points[0].index < points[1].index)
        );
        assert!(matches!(
            chart_render_samples(&original, false),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    #[test]
    fn chart_sampling_keeps_gaps_and_small_curves_unchanged() {
        use super::{ChartKind, SwagChartOptions, chart_geometry};
        let options = SwagChartOptions {
            kind: ChartKind::Area,
            width: 100.0,
            height: 100.0,
            auto_range: true,
            smooth: true,
            downsample: true,
            ..Default::default()
        };
        let data: slint::ModelRc<f32> = [1.0, 3.0, 2.0, f32::NAN, 8.0, 4.0].into();
        let sampled = chart_geometry(
            Default::default(),
            data.clone(),
            Default::default(),
            options.clone(),
        );
        let exact = chart_geometry(
            Default::default(),
            data,
            Default::default(),
            SwagChartOptions {
                downsample: false,
                ..options.clone()
            },
        );
        assert_eq!(
            sampled.shapes.row_data(0).unwrap().line,
            exact.shapes.row_data(0).unwrap().line
        );
        assert_eq!(
            sampled.shapes.row_data(0).unwrap().area,
            exact.shapes.row_data(0).unwrap().area
        );
        let mut values: Vec<_> = (0..10_000).map(|index| (index % 31) as f32).collect();
        values[5000] = f32::NAN;
        let geometry = chart_geometry(
            Default::default(),
            super::widget_model(values),
            Default::default(),
            options,
        );
        let shape = geometry.shapes.row_data(0).unwrap();
        assert_eq!(shape.line.matches('M').count(), 2);
        assert_eq!(shape.area.matches('Z').count(), 2);
        assert!(!geometry.samples.row_data(5000).unwrap().valid);
        for kind in [ChartKind::Bars, ChartKind::Scatter] {
            let geometry = chart_geometry(
                Default::default(),
                [1.0, 2.0, 3.0].into(),
                Default::default(),
                SwagChartOptions {
                    kind,
                    width: 100.0,
                    height: 100.0,
                    auto_range: true,
                    ..Default::default()
                },
            );
            let shape = geometry.shapes.row_data(0).unwrap();
            assert!(shape.line.is_empty() && shape.area.is_empty());
        }
    }

    #[test]
    fn chart_geometry_tracks_row_edits_insertions_and_nested_series() {
        use super::{SwagChartOptions, SwagChartSeries, chart_geometry};
        use std::rc::Rc;
        let data = Rc::new(slint::VecModel::from(vec![10.0, 20.0]));
        let labels = Rc::new(slint::VecModel::from(vec!["A".into(), "B".into()]));
        let series = Rc::new(slint::VecModel::from(vec![SwagChartSeries {
            values: data.clone().into(),
            ..Default::default()
        }]));
        let tracker = Box::pin(i_slint_core::properties::PropertyTracker::<true>::default());
        let evaluate = || {
            tracker.as_ref().evaluate(|| {
                chart_geometry(
                    series.clone().into(),
                    Default::default(),
                    labels.clone().into(),
                    SwagChartOptions {
                        width: 400.0,
                        height: 200.0,
                        auto_range: true,
                        include_zero: true,
                        ..Default::default()
                    },
                )
            })
        };
        let before = evaluate();
        assert!(!tracker.as_ref().is_dirty());
        data.set_row_data(0, 15.0);
        assert!(tracker.as_ref().is_dirty());
        assert_ne!(
            evaluate().shapes.row_data(0).unwrap().line,
            before.shapes.row_data(0).unwrap().line
        );
        data.push(30.0);
        assert!(tracker.as_ref().is_dirty());
        assert_eq!(evaluate().count, 3);
        labels.set_row_data(0, "Updated".into());
        assert!(tracker.as_ref().is_dirty());
        assert_eq!(evaluate().samples.row_data(0).unwrap().label, "Updated");
        series.set_row_data(
            0,
            SwagChartSeries {
                values: [1.0].into(),
                ..Default::default()
            },
        );
        assert!(tracker.as_ref().is_dirty());
        assert_eq!(evaluate().count, 1);
    }

    #[test]
    fn chart_ranges_and_gaps_keep_coordinates_finite() {
        use super::{ChartKind, SwagChartOptions, chart_geometry};
        let options = SwagChartOptions {
            width: 400.0,
            height: 200.0,
            kind: ChartKind::Area,
            auto_range: true,
            smooth: true,
            ..Default::default()
        };
        assert_eq!(
            chart_geometry(
                Default::default(),
                [].into(),
                Default::default(),
                options.clone()
            )
            .count,
            0
        );
        for values in [
            vec![5.0],
            vec![0.0, 0.0],
            vec![-40.0, -10.0, 20.0],
            vec![f32::MAX, f32::MAX],
            vec![f32::NAN, 2.0, f32::INFINITY, -3.0],
        ] {
            let geometry = chart_geometry(
                Default::default(),
                super::widget_model(values),
                Default::default(),
                options.clone(),
            );
            for sample in geometry.samples.iter() {
                assert!(sample.x.is_finite() && sample.y.is_finite());
                assert!((0.0..=200.0).contains(&sample.y));
            }
            for shape in geometry.shapes.iter() {
                assert!(!shape.line.contains("NaN") && !shape.area.contains("inf"));
            }
        }
        let gap = chart_geometry(
            Default::default(),
            [1.0, f32::NAN, 3.0].into(),
            Default::default(),
            options,
        );
        assert_eq!(gap.shapes.row_data(0).unwrap().line.matches('M').count(), 2);
        assert!(!gap.samples.row_data(1).unwrap().valid);
    }

    #[test]
    fn chart_bars_group_series_and_support_negative_values() {
        use super::{ChartKind, SwagChartOptions, SwagChartSeries, chart_geometry};
        let series = [
            SwagChartSeries {
                values: [-10.0, 20.0].into(),
                ..Default::default()
            },
            SwagChartSeries {
                values: [15.0, -5.0].into(),
                ..Default::default()
            },
        ];
        for kind in [ChartKind::Bars, ChartKind::HorizontalBars, ChartKind::Steam] {
            let chart = chart_geometry(
                series.clone().into(),
                Default::default(),
                Default::default(),
                SwagChartOptions {
                    width: 400.0,
                    height: 200.0,
                    kind,
                    auto_range: true,
                    include_zero: true,
                    ..Default::default()
                },
            );
            for shape in chart.shapes.iter() {
                for point in shape.points.iter() {
                    assert!(point.width >= 0.0 && point.height >= 0.0);
                    assert!(point.x >= 0.0 && point.x + point.width <= 400.01);
                    assert!(point.y >= 0.0 && point.y + point.height <= 200.01);
                }
            }
            if kind != ChartKind::Steam {
                let a = chart
                    .shapes
                    .row_data(0)
                    .unwrap()
                    .points
                    .row_data(0)
                    .unwrap();
                let b = chart
                    .shapes
                    .row_data(1)
                    .unwrap()
                    .points
                    .row_data(0)
                    .unwrap();
                assert!(if kind == ChartKind::Bars {
                    a.x + a.width <= b.x + 0.01
                } else {
                    a.y + a.height <= b.y + 0.01
                });
            }
        }
    }

    #[test]
    fn chart_steps_and_donut_preserve_sample_meaning() {
        use super::{ChartKind, SwagChartOptions, chart_geometry};
        let options = SwagChartOptions {
            width: 400.0,
            height: 200.0,
            kind: ChartKind::Step,
            auto_range: true,
            ..Default::default()
        };
        let steps = chart_geometry(
            Default::default(),
            [2.0, 8.0, 4.0].into(),
            Default::default(),
            options.clone(),
        );
        let path = steps.shapes.row_data(0).unwrap();
        assert!(path.line.contains('H') && path.line.contains('V') && path.area.ends_with('Z'));
        let donut = chart_geometry(
            Default::default(),
            [2.0, 0.0, -1.0, 6.0].into(),
            Default::default(),
            SwagChartOptions {
                kind: ChartKind::Donut,
                ..options
            },
        );
        assert_eq!(donut.shapes.row_count(), 2);
        assert!((donut.samples.row_data(0).unwrap().end - 0.25).abs() < 0.0001);
        assert!((donut.samples.row_data(3).unwrap().end - 1.0).abs() < 0.0001);
        assert_eq!(
            donut
                .shapes
                .row_data(1)
                .unwrap()
                .points
                .row_data(0)
                .unwrap()
                .index,
            3
        );
    }

    #[test]
    fn number_steps_and_limits_handle_non_finite_values() {
        use super::normalized_number;
        assert!((normalized_number(0.36, 0.0, 1.0, 0.1) - 0.4).abs() < 0.0001);
        assert_eq!(normalized_number(99.0, -10.0, 10.0, 0.5), 10.0);
        assert_eq!(normalized_number(-99.0, -10.0, 10.0, 0.5), -10.0);
        assert_eq!(normalized_number(f32::NAN, 3.0, 20.0, 1.0), 3.0);
        assert_eq!(normalized_number(f32::INFINITY, 3.0, 20.0, 1.0), 3.0);
        assert_eq!(normalized_number(5.0, 10.0, 0.0, 1.0), 10.0);
        assert_eq!(normalized_number(0.123, 0.0, 1.0, 0.0), 0.123);
    }

    #[test]
    fn keyboard_navigation_skips_disabled_and_empty_models() {
        use super::next_selectable;
        assert_eq!(
            next_selectable(4, 0, 1, |index| index == 0 || index == 3),
            3
        );
        assert_eq!(
            next_selectable(4, 0, -1, |index| index == 0 || index == 3),
            3
        );
        assert_eq!(next_selectable(4, -1, 1, |index| index == 2), 2);
        assert_eq!(next_selectable(4, -1, -1, |_| true), 3);
        assert_eq!(next_selectable(4, 2, 1, |_| false), -1);
        assert_eq!(next_selectable(0, -1, 1, |_| true), -1);
    }

    #[test]
    fn table_sorting_keeps_original_row_indices_and_stable_ties() {
        use super::{SwagTableRow, table_order, widget_model};
        let rows = widget_model(
            [("b", "12"), ("a", "2"), ("c", "120"), ("d", "12")]
                .into_iter()
                .map(|(id, number)| SwagTableRow {
                    id: id.into(),
                    cells: widget_model(vec![id.into(), number.into()]),
                })
                .collect(),
        );
        assert_eq!(table_order(&rows, 1, true), vec![1, 0, 3, 2]);
        assert_eq!(table_order(&rows, 1, false), vec![2, 0, 3, 1]);
        assert_eq!(table_order(&rows, 0, true), vec![1, 0, 2, 3]);
        assert_eq!(table_order(&rows, -1, true), vec![0, 1, 2, 3]);
        assert_eq!(table_order(&rows, 99, true), vec![0, 1, 2, 3]);
        let mixed = widget_model(
            ["2", "10", "11a", "Alpha", "alpha", "NaN"]
                .into_iter()
                .map(|value| SwagTableRow {
                    cells: widget_model(vec![value.into()]),
                    ..Default::default()
                })
                .collect(),
        );
        assert_eq!(table_order(&mixed, 0, true), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(table_order(&mixed, 0, false), vec![5, 3, 4, 2, 1, 0]);
    }

    #[test]
    fn table_sorting_tracks_insertions_rows_and_nested_cell_models() {
        use super::{SwagTableRow, table_order, widget_model};
        use slint::{Model, ModelRc, VecModel};
        use std::rc::Rc;
        let cells = Rc::new(VecModel::from(vec!["First".into(), "10".into()]));
        let rows = Rc::new(VecModel::from(vec![
            SwagTableRow {
                id: "first".into(),
                cells: cells.clone().into(),
            },
            SwagTableRow {
                id: "second".into(),
                cells: widget_model(vec!["Second".into(), "20".into()]),
            },
        ]));
        let model: ModelRc<_> = rows.clone().into();
        let tracker = Box::pin(i_slint_core::properties::PropertyTracker::<false>::default());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, 1, true)),
            vec![0, 1]
        );
        assert!(!tracker.is_dirty());
        cells.set_row_data(0, "Renamed".into());
        assert!(!tracker.is_dirty());
        cells.set_row_data(1, "30".into());
        assert!(tracker.is_dirty());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, 1, true)),
            vec![1, 0]
        );
        rows.push(SwagTableRow {
            id: "third".into(),
            cells: widget_model(vec!["Third".into(), "5".into()]),
        });
        assert!(tracker.is_dirty());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, 1, true)),
            vec![2, 1, 0]
        );
        rows.set_row_data(
            0,
            SwagTableRow {
                id: "first".into(),
                cells: widget_model(vec!["First".into(), "1".into()]),
            },
        );
        assert!(tracker.is_dirty());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, 1, true)),
            vec![0, 2, 1]
        );
        rows.remove(1);
        assert!(tracker.is_dirty());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, 1, true)),
            vec![0, 1]
        );
        tracker.as_ref().evaluate(|| table_order(&model, -1, true));
        rows.push(SwagTableRow::default());
        assert!(tracker.is_dirty());
        assert_eq!(
            tracker.as_ref().evaluate(|| table_order(&model, -1, true)),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn tree_folding_preserves_hierarchy_and_handles_cycles() {
        use super::{SwagTreeNode, tree_rows, widget_model};
        let nodes = widget_model(
            [
                ("root", ""),
                ("child", "root"),
                ("leaf", "child"),
                ("orphan", "missing"),
                ("a", "b"),
                ("b", "a"),
            ]
            .into_iter()
            .map(|(id, parent)| SwagTreeNode {
                id: id.into(),
                parent_id: parent.into(),
                title: id.into(),
                ..Default::default()
            })
            .collect(),
        );
        let collapsed = tree_rows(&nodes, &[]);
        assert_eq!(
            collapsed
                .iter()
                .map(|row| row.node.id.as_str())
                .collect::<Vec<_>>(),
            vec!["root", "orphan", "a"]
        );
        let expanded = tree_rows(
            &nodes,
            &["root".into(), "child".into(), "a".into(), "b".into()],
        );
        assert_eq!(expanded.len(), 6);
        assert_eq!(expanded[2].node.id, "leaf");
        assert_eq!(expanded[2].depth, 2);
        assert_eq!(expanded[2].source_index, 2);
        assert!(expanded[0].has_children);
    }

    #[test]
    fn calendar_handles_leap_years_week_alignment_and_date_limits() {
        use super::{
            SwagDate, bounded_date, calendar_days, normalized_date, public_date, shift_date,
        };
        use chrono::Datelike;
        let leap = calendar_days(2024, 2);
        assert_eq!(leap.len(), 42);
        assert_eq!(
            normalized_date(leap[0].date.clone()).weekday(),
            chrono::Weekday::Mon
        );
        assert_eq!(leap.iter().filter(|cell| cell.in_month).count(), 29);
        assert_eq!(
            bounded_date(
                SwagDate {
                    year: 2026,
                    month: 1,
                    day: 1
                },
                SwagDate {
                    year: 2024,
                    month: 1,
                    day: 1
                },
                SwagDate {
                    year: 2024,
                    month: 12,
                    day: 31
                },
            ),
            SwagDate {
                year: 2024,
                month: 12,
                day: 31
            },
        );
        assert_eq!(
            calendar_days(2023, 2)
                .iter()
                .filter(|cell| cell.in_month)
                .count(),
            28
        );
        assert_eq!(
            public_date(normalized_date(SwagDate {
                year: 2023,
                month: 2,
                day: 31
            })),
            SwagDate {
                year: 2023,
                month: 2,
                day: 28
            }
        );
        assert_eq!(
            shift_date(
                SwagDate {
                    year: 2024,
                    month: 2,
                    day: 28
                },
                1
            ),
            SwagDate {
                year: 2024,
                month: 2,
                day: 29
            }
        );
        assert_eq!(
            shift_date(
                SwagDate {
                    year: 2024,
                    month: 2,
                    day: 28
                },
                i32::MAX
            ),
            SwagDate {
                year: 9999,
                month: 12,
                day: 31
            }
        );
        assert_eq!(
            shift_date(
                SwagDate {
                    year: 2024,
                    month: 2,
                    day: 28
                },
                i32::MIN
            ),
            SwagDate {
                year: 1,
                month: 1,
                day: 1
            }
        );
    }

    #[cfg(feature = "files")]
    #[test]
    fn file_selection_keeps_order_and_removes_empty_and_duplicate_paths() {
        let files = file_model(
            ["", "reports/one.pdf", "reports/one.pdf", "images/два.png"]
                .into_iter()
                .map(std::path::PathBuf::from)
                .collect(),
        );
        assert_eq!(
            files
                .iter()
                .map(|file| file.to_string())
                .collect::<Vec<_>>(),
            vec!["reports/one.pdf", "images/два.png"]
        );
        assert_eq!(file_label(&files), "2 files selected");
        assert_eq!(
            file_label(&file_model(vec!["reports/one.pdf".into()])),
            "one.pdf"
        );
        assert_eq!(file_label(&file_model(Vec::new())), "");
    }

    #[test]
    fn code_languages_accept_documented_aliases() {
        for (aliases, language) in [
            (vec!["rust", "rs"], "rust"),
            (vec!["css"], "css"),
            (vec!["html", "htm"], "html"),
            (vec!["javascript", "js"], "javascript"),
            (vec!["typescript", "ts"], "typescript"),
            (vec!["jsx", "tsx"], "tsx"),
            (vec!["cpp", "c++", "cxx"], "cpp"),
            (vec!["go", "golang"], "go"),
        ] {
            for alias in aliases {
                assert_eq!(
                    code_language(&format!(" {} ", alias.to_uppercase())),
                    language
                );
            }
        }
        assert_eq!(code_language("unknown"), "text");
    }

    #[test]
    fn new_code_languages_preserve_source_and_produce_styled_text() {
        for (language, code) in [
            ("css", ".button:hover { color: #fff; padding: 12px 5%; }\n"),
            (
                "html",
                "  <button data-label=\"Привіт & Go\">Save</button>\n",
            ),
            ("js", "export const message = 'Hello'\n"),
            ("ts", "interface Props { title: string }\n"),
            (
                "tsx",
                "export const App = () => <button>{ready ? 'Save' : 'Wait'}</button>\n",
            ),
            ("cpp", "#include <string>\nconst auto title = \"Hello\";\n"),
            ("go", "package main\nvar title = \"Привіт\"\n"),
        ] {
            let tokens = code_tokens(code, language);
            assert_eq!(
                tokens
                    .iter()
                    .map(|(text, _)| text.as_str())
                    .collect::<String>(),
                code,
                "{language}"
            );
            assert_ne!(
                highlight_code(code, language),
                slint::StyledText::from_plain_text(code),
                "{language}"
            );
        }
    }

    #[test]
    fn css_colors_selectors_properties_units_and_comments() {
        let tokens = code_tokens(
            ".button { background-color: #fff; width: 50%; opacity: .5; content: 'https://example'; /* note */ }",
            "css",
        );
        for (text, color) in [
            (".button", "#8cb7ff"),
            ("background-color", "#7bcac4"),
            ("#fff", "#e7bb70"),
            ("50%", "#e7bb70"),
            (".5", "#e7bb70"),
            ("'https://example'", "#b4d995"),
            ("/* note */", "#858181"),
        ] {
            assert!(
                tokens
                    .iter()
                    .any(|(token, actual)| token == text && *actual == color),
                "{text}"
            );
        }
    }

    #[test]
    fn html_colors_attributes_and_embedded_styles_and_scripts() {
        let source = "<div data-kind='demo'>const text</div><style>.item { color: #fff; }</style><script>const count = 2</script><!-- note -->";
        let tokens = code_tokens(source, "html");
        assert_eq!(
            tokens
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<String>(),
            source
        );
        for (text, color) in [
            ("div", "#7bcac4"),
            ("data-kind", "#8cb7ff"),
            ("const text", ""),
            ("color", "#7bcac4"),
            ("#fff", "#e7bb70"),
            ("const", "#c6a0f6"),
            ("<!-- note -->", "#858181"),
        ] {
            assert!(
                tokens
                    .iter()
                    .any(|(token, actual)| token == text && *actual == color),
                "{text}"
            );
        }
    }

    #[test]
    fn tsx_tracks_attributes_nested_elements_and_expressions() {
        let source = "export const App = () => <Button onClick={() => save('draft')}>{items.map(item => <span>{item.title}</span>)}Save and return</Button>";
        let tokens = code_tokens(source, "tsx");
        assert_eq!(
            tokens
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<String>(),
            source
        );
        for (text, color) in [
            ("export", "#c6a0f6"),
            ("Button", "#7bcac4"),
            ("onClick", "#8cb7ff"),
            ("save", "#8cb7ff"),
            ("'draft'", "#b4d995"),
            ("span", "#7bcac4"),
            ("Save and return", ""),
        ] {
            assert!(
                tokens
                    .iter()
                    .any(|(token, actual)| token.contains(text) && *actual == color),
                "{text}"
            );
        }
        let template = code_tokens("const message = \u{60}Hello ${name}\u{60}", "js");
        assert!(
            template
                .iter()
                .any(|(text, color)| text.starts_with('\u{60}') && *color == "#b4d995")
        );
        let comparisons = code_tokens(
            "const minimum = left<right ? left : right\nconst identity = <T,>(value: T) => value\nexport const App = () => <button>Save</button>",
            "tsx",
        );
        assert!(
            comparisons
                .iter()
                .any(|(text, color)| text == "export" && *color == "#c6a0f6")
        );
        assert!(
            comparisons
                .iter()
                .any(|(text, color)| text == "button" && *color == "#7bcac4")
        );
    }

    #[test]
    fn cpp_and_go_keep_raw_strings_and_character_literals_intact() {
        let cpp = code_tokens(
            r##"#include <string>
const auto text = R"tag(quote " and /* literal */)tag";
char letter = 'x';"##,
            "c++",
        );
        assert!(
            cpp.iter()
                .any(|(text, color)| text == "#include" && *color == "#c6a0f6")
        );
        assert!(
            cpp.iter()
                .any(|(text, color)| text == "<string>" && *color == "#b4d995")
        );
        assert!(cpp.iter().any(|(text, color)| text.starts_with("R\"tag(")
            && text.ends_with(")tag\"")
            && *color == "#b4d995"));
        assert!(
            cpp.iter()
                .any(|(text, color)| text == "'x'" && *color == "#b4d995")
        );
        let go = code_tokens(
            "package main\nvar text = \u{60}line one\n\"line two\"\u{60}\nvar letter = '界'",
            "go",
        );
        assert!(
            go.iter()
                .any(|(text, color)| text == "package" && *color == "#c6a0f6")
        );
        assert!(go.iter().any(|(text, color)| text.starts_with('\u{60}')
            && text.contains("\n\"line two\"")
            && *color == "#b4d995"));
        assert!(
            go.iter()
                .any(|(text, color)| text == "'界'" && *color == "#b4d995")
        );
    }

    #[test]
    fn multi_select_toggles_independently_and_keeps_selection_order() {
        let selected = toggle_selection(&[], 2, 4);
        assert_eq!(selected, vec![2]);
        let selected = toggle_selection(&selected, 0, 4);
        assert_eq!(selected, vec![2, 0]);
        assert_eq!(toggle_selection(&selected, 2, 4), vec![0]);
        assert_eq!(toggle_selection(&[1], 1, 4), Vec::<i32>::new());
    }

    #[test]
    fn multi_select_discards_duplicate_and_missing_options() {
        assert_eq!(toggle_selection(&[-1, 0, 0, 4, 2, 2], 1, 3), vec![0, 2, 1]);
        assert_eq!(toggle_selection(&[1, 1, 2], 1, 3), vec![2]);
        assert_eq!(toggle_selection(&[0, 1, 2], -1, 2), vec![0, 1]);
        assert!(toggle_selection(&[0, 1], 0, 0).is_empty());
    }

    #[test]
    fn code_display_preserves_whitespace_unicode_and_literal_markup() {
        let code = "  <font color=\"red\">Привіт & Rust 🦀</font>\n\n\t**literal** [link](url)\n";
        assert_eq!(
            highlight_code(code, "text"),
            slint::StyledText::from_plain_text(code)
        );
    }

    #[test]
    fn code_highlighting_keeps_strings_and_nested_comments_intact() {
        let code = "fn main() { let café = \"if \\\"//\\\"\"; /* outer /* inner */ end */ }";
        let tokens = code_tokens(code, "rust");
        assert_eq!(
            tokens
                .iter()
                .map(|(text, _)| text.as_str())
                .collect::<String>(),
            code
        );
        assert!(
            tokens
                .iter()
                .any(|(text, color)| text == "fn" && *color == "#c6a0f6")
        );
        assert!(
            tokens
                .iter()
                .any(|(text, color)| text == "\"if \\\"//\\\"\"" && *color == "#b4d995")
        );
        assert!(
            tokens
                .iter()
                .any(|(text, color)| text == "/* outer /* inner */ end */" && *color == "#858181")
        );
    }

    #[test]
    fn code_highlighting_respects_language_and_handles_unfinished_strings() {
        let json = code_tokens("{\"enabled\": true, \"count\": 42}", "JSON");
        assert!(
            json.iter()
                .any(|(text, color)| text == "true" && *color == "#c6a0f6")
        );
        assert!(
            json.iter()
                .any(|(text, color)| text == "42" && *color == "#e7bb70")
        );
        let slint = code_tokens("in-out property <string> name: \"unfinished", "slint");
        assert!(
            slint
                .iter()
                .any(|(text, color)| text == "in-out" && *color == "#c6a0f6")
        );
        assert_eq!(slint.last().unwrap(), &("\"unfinished".into(), "#b4d995"));
        assert_eq!(
            code_tokens("let value = true", "python"),
            vec![("let value = true".into(), "")]
        );
    }

    #[test]
    fn code_filters_pasted_input_and_advances_by_accepted_characters() {
        let result = edit_code(&[], 0, "a1-2b3", 3, CodeInputMode::Number);
        assert_eq!(result.value, "123");
        assert_eq!(result.next_index, 2);
        assert!(result.complete);
        assert_eq!(result.cells.row_count(), 3);

        let result = edit_code(&["7".into()], 0, "abc", 3, CodeInputMode::Number);
        assert_eq!(result.value, "7");
        assert_eq!(result.next_index, 0);
        assert!(!result.complete);
    }

    #[test]
    fn code_supports_unicode_letters_and_unrestricted_printable_input() {
        let result = edit_code(&[], 0, "А1ї!B", 3, CodeInputMode::Text);
        assert_eq!(result.value, "АїB");
        assert!(result.complete);
        let result = edit_code(&[], 0, "🙂 1\n!", 4, CodeInputMode::Key);
        assert_eq!(result.value, "🙂 1!");
        assert!(result.complete);
    }

    #[test]
    fn code_preserves_empty_cells_and_supports_resizing() {
        let result = edit_code(
            &["1".into(), "2".into(), "3".into()],
            1,
            "",
            3,
            CodeInputMode::Number,
        );
        assert_eq!(result.value, "13");
        assert_eq!(result.cells.row_data(1).unwrap(), "");
        assert!(!result.complete);
        let result = edit_code(&["1".into()], -1, "", 100, CodeInputMode::Number);
        assert_eq!(result.cells.row_count(), 100);
        let result = edit_code(&[], 0, "1", 0, CodeInputMode::Number);
        assert_eq!(result.next_index, -1);
        assert!(!result.complete);
    }

    #[test]
    fn mask_formats_digits_without_putting_separators_in_the_value() {
        let result = edit_mask("XXX-XXX-XXX", "", "12a34567890", -1, 0);
        assert_eq!(result.text, "123-456-789");
        assert_eq!(result.value, "123456789");
        assert!(result.complete);
        let result = edit_mask("XXX XXX XXX", "", "123 456 789", -1, 0);
        assert_eq!(result.text, "123 456 789");
        assert_eq!(result.value, "123456789");
        assert_eq!(edit_mask("XXX-XXX-XXX", "", "123", -1, 0).text, "123");
    }

    #[test]
    fn mask_keeps_the_caret_next_to_edited_digits() {
        let result = edit_mask("XXX-XXX", "123", "1234", 4, 0);
        assert_eq!(result.text, "123-4");
        assert_eq!(result.cursor, 5);
        let result = edit_mask("XXX-XXX", "123-456", "193-456", 2, 0);
        assert_eq!(result.cursor, 2);
    }

    #[test]
    fn mask_deletion_skips_separators_in_both_directions() {
        let result = edit_mask("XXX-XXX", "123-456", "123456", 3, -1);
        assert_eq!(result.text, "124-56");
        assert_eq!(result.cursor, 2);
        let result = edit_mask("XXX-XXX", "123-456", "123456", 3, 1);
        assert_eq!(result.text, "123-56");
        assert_eq!(result.cursor, 3);
        assert!(!result.complete);
    }

    #[test]
    fn mask_handles_changed_lengths_empty_masks_and_unicode_input() {
        let result = edit_mask("XXX XXX XXXX", "", "1234567890", -1, 0);
        assert_eq!(result.value, "1234567890");
        assert_eq!(result.text, "123 456 7890");
        assert!(result.complete);
        let result = edit_mask("", "", "123", -1, 0);
        assert_eq!(result.value, "");
        assert_eq!(result.text, "");
        assert!(!result.complete);
        let result = edit_mask("XXX-XXX", "", "12ї3", 3, 0);
        assert_eq!(result.value, "123");
        assert_eq!(result.cursor, 2);
    }
}
