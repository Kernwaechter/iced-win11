//! Transitions: toggle switch, sidebar, expanders, page changes and the dialog. If "Animation effects" are switched off in
//! Windows, everything changes at once.

use crate::colors::Colors;
use crate::keyboard::WithoutFocus;
use crate::{style, system};
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay, renderer};
use iced::animation::Easing;
use iced::time::{Duration, Instant};
use iced::widget::toggler::Status;
use iced::{Animation, Background, Border, Color, Element, Event, Length, Rectangle, Renderer, Shadow, Size, Theme, Transformation, Vector, mouse, window};

/// The state of a transition between two positions
struct Transition {
    animation: Animation<bool>,
    now: Instant,
}

impl Transition {
    fn at_rest(value: bool, millis: u64) -> Animation<bool> {
        Animation::new(value).duration(Duration::from_millis(millis)).easing(Easing::EaseOutCubic)
    }

    fn new(value: bool, millis: u64) -> Self {
        Self {
            animation: Self::at_rest(value, millis),
            now: Instant::now(),
        }
    }

    fn follow(&mut self, target: bool, now: Instant, millis: u64) {
        if self.animation.value() != target {
            if system::animations() {
                self.animation = self.animation.clone().duration(Duration::from_millis(millis));
                self.animation.go_mut(target, now);
            } else {
                self.animation = Self::at_rest(target, millis);
            }
        }
        self.now = now;
    }

    /// 0 for `false`, 1 for `true`, in between while the transition runs
    fn progress(&self) -> f32 {
        self.animation.interpolate(0.0, 1.0, self.now)
    }

    fn running(&self) -> bool {
        self.animation.is_animating(self.now)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    }
}

fn solid(b: Background) -> Color {
    match b {
        Background::Color(c) => c,
        Background::Gradient(_) => Color::TRANSPARENT,
    }
}

// ---- Toggle switch ------------------------------------------------------------------------------

const SWITCH_MS: u64 = 167;

/// Draws track and knob over a `toggler` whose own ones are transparent. Operation and label remain those of iced.
pub(crate) struct Switch<'a, M> {
    pub(crate) content: Element<'a, M>,
    pub(crate) on: bool,
    pub(crate) enabled: bool,
}

impl<M> Widget<M, Theme, Renderer> for Switch<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Transition>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Transition::new(self.on, SWITCH_MS))
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget_mut()
            .update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let transition = tree.state.downcast_mut::<Transition>();
            transition.follow(self.on, *now, SWITCH_MS);
            if transition.running() {
                shell.request_redraw();
            }
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
        let Some(track) = layout.children().next().map(|l| l.bounds()) else { return };
        let hovered = cursor.is_over(layout.bounds());
        let style_for = |on| {
            crate::style::toggler(
                theme,
                match (self.enabled, hovered) {
                    (false, _) => Status::Disabled { is_toggled: on },
                    (true, true) => Status::Hovered { is_toggled: on },
                    (true, false) => Status::Active { is_toggled: on },
                },
            )
        };
        let (off, on, t) = (style_for(false), style_for(true), tree.state.downcast_ref::<Transition>().progress());
        let round = (track.height / 2.0).into();
        renderer.fill_quad(
            renderer::Quad {
                bounds: track,
                border: Border {
                    radius: round,
                    width: lerp(off.background_border_width, on.background_border_width, t),
                    color: blend(off.background_border_color, on.background_border_color, t),
                },
                ..renderer::Quad::default()
            },
            blend(solid(off.background), solid(on.background), t),
        );
        let inset = (lerp(off.padding_ratio, on.padding_ratio, t) * track.height).round();
        let diameter = track.height - 2.0 * inset;
        let knob = Rectangle {
            x: track.x + inset + (track.width - track.height) * t,
            y: track.y + inset,
            width: diameter,
            height: diameter,
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds: knob,
                border: Border {
                    radius: round,
                    ..Border::default()
                },
                ..renderer::Quad::default()
            },
            blend(solid(off.foreground), solid(on.foreground), t),
        );
    }
}

// ---- Width of the sidebar -----------------------------------------------------------------------

const WIDTH_MS: u64 = 200;

/// Gives its content a width that glides between `wide` and `narrow`, and cuts off what sticks out
pub(crate) struct Width<'a, M> {
    pub(crate) content: Element<'a, M>,
    pub(crate) is_narrow: bool,
    pub(crate) wide: f32,
    pub(crate) narrow: f32,
}

impl<M> Width<'_, M> {
    fn width_at(&self, transition: &Transition) -> f32 {
        lerp(self.wide, self.narrow, transition.progress())
    }
}

/// Where there is nothing to see, the mouse should not hit anything either
fn within(cursor: mouse::Cursor, bounds: Rectangle) -> mouse::Cursor {
    if cursor.is_over(bounds) { cursor } else { mouse::Cursor::Unavailable }
}

impl<M> Widget<M, Theme, Renderer> for Width<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Transition>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Transition::new(self.is_narrow, WIDTH_MS))
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fill)
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let current = self.width_at(tree.state.downcast_ref());
        // While expanding, the content is laid out at full width right away so that nothing wraps
        let target = if self.is_narrow { self.narrow } else { self.wide };
        let space = layout::Limits::new(Size::ZERO, Size::new(current.max(target), limits.max().height));
        let child = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, &space);
        layout::Node::with_children(Size::new(current, child.size().height), vec![child])
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().operate(&mut tree.children[0], child, renderer, operation);
        }
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let transition = tree.state.downcast_mut::<Transition>();
            transition.follow(self.is_narrow, *now, WIDTH_MS);
            if (self.width_at(transition) - layout.bounds().width).abs() > 0.01 {
                shell.invalidate_layout();
                shell.request_redraw();
            }
            if transition.running() {
                shell.request_redraw();
            }
        }
        if let Some(child) = layout.children().next() {
            let bounds = layout.bounds();
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                within(cursor, bounds),
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        layout.children().next().map_or_else(Default::default, |child| {
            self.content
                .as_widget()
                .mouse_interaction(&tree.children[0], child, within(cursor, layout.bounds()), viewport, renderer)
        })
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (Some(child), Some(bounds)) = (layout.children().next(), layout.bounds().intersection(viewport)) else {
            return;
        };
        renderer.with_layer(bounds, |r| {
            self.content
                .as_widget()
                .draw(&tree.children[0], r, theme, style, child, within(cursor, layout.bounds()), &bounds);
        });
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let child = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], child, renderer, viewport, translation)
    }
}

// ---- Expanding ----------------------------------------------------------------------------------

const REVEAL_MS: u64 = 250;

/// Slides its content open from the top and closed again. While closed it can neither be seen nor operated.
pub(crate) struct Reveal<'a, M> {
    pub(crate) content: Element<'a, M>,
    pub(crate) open: bool,
}

impl<M> Widget<M, Theme, Renderer> for Reveal<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Transition>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Transition::new(self.open, REVEAL_MS))
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let progress = tree.state.downcast_ref::<Transition>().progress();
        let width = limits.max().width;
        if progress <= 0.0 {
            return layout::Node::new(Size::new(width, 0.0));
        }
        let space = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let child = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, &space);
        let full = child.size().height;
        let visible = full * progress;
        layout::Node::with_children(Size::new(width, visible), vec![child.move_to((0.0, visible - full))])
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let (true, Some(child)) = (self.open, layout.children().next()) {
            self.content.as_widget_mut().operate(&mut tree.children[0], child, renderer, operation);
        }
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let transition = tree.state.downcast_mut::<Transition>();
            let before = transition.progress();
            transition.follow(self.open, *now, REVEAL_MS);
            if transition.progress() != before {
                shell.invalidate_layout();
                shell.request_redraw();
            }
            if transition.running() {
                shell.request_redraw();
            }
        }
        if let (true, Some(child)) = (self.open, layout.children().next()) {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                within(cursor, layout.bounds()),
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        layout.children().next().map_or_else(Default::default, |child| {
            self.content
                .as_widget()
                .mouse_interaction(&tree.children[0], child, within(cursor, layout.bounds()), viewport, renderer)
        })
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (Some(child), Some(bounds)) = (layout.children().next(), layout.bounds().intersection(viewport)) else {
            return;
        };
        let paint = |r: &mut Renderer, clip: &Rectangle| {
            self.content
                .as_widget()
                .draw(&tree.children[0], r, theme, style, child, within(cursor, layout.bounds()), clip)
        };
        // Fully open no clipping is needed, so the focus frame may stick out
        if tree.state.downcast_ref::<Transition>().running() {
            renderer.with_layer(bounds, |r| paint(r, &bounds));
        } else {
            paint(renderer, viewport);
        }
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let child = layout.children().next().filter(|_| self.open)?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], child, renderer, viewport, translation)
    }
}

// ---- Page change --------------------------------------------------------------------------------

const ENTRANCE_MS: u64 = 300;
/// How far below its place a new page starts
const RISE: f32 = 28.0;

struct PageState {
    key: u64,
    transition: Transition,
}

/// Lets a new page slide in from below and fade in. It is new when the key changes.
pub(crate) struct Entrance<'a, M> {
    pub(crate) content: Element<'a, M>,
    pub(crate) key: u64,
}

impl<M> Widget<M, Theme, Renderer> for Entrance<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PageState>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(PageState {
            key: self.key,
            transition: Transition::new(true, ENTRANCE_MS),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<PageState>();
            if state.key != self.key {
                state.key = self.key;
                state.transition = Transition::new(false, ENTRANCE_MS);
            }
            state.transition.follow(true, *now, ENTRANCE_MS);
            if state.transition.running() {
                shell.request_redraw();
            }
        }
        self.content
            .as_widget_mut()
            .update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<PageState>();
        let content = |r: &mut Renderer| self.content.as_widget().draw(&tree.children[0], r, theme, style, layout, cursor, viewport);
        let Some(bounds) = layout.bounds().intersection(viewport).filter(|_| state.transition.running()) else {
            return content(renderer);
        };
        let t = state.transition.progress();
        renderer.with_layer(bounds, |r| r.with_translation(Vector::new(0.0, RISE * (1.0 - t)), content));
        // iced cannot make a group translucent: a surface in the color behind it fades out instead
        let c = Colors::of(theme);
        let cover = over(c.layer, c.background).scale_alpha(1.0 - t);
        renderer.with_layer(bounds, |r| {
            r.fill_quad(
                renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                },
                cover,
            )
        });
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

/// The opaque color that results from `top` over `bottom`
fn over(top: Color, bottom: Color) -> Color {
    Color {
        a: 1.0,
        ..blend(bottom, top, top.a)
    }
}

// ---- Dialog -------------------------------------------------------------------------------------

const OPEN_MS: u64 = 250;
const CLOSE_MS: u64 = 167;
/// Up to this progress the empty window surface appears, after that its content
const SURFACE: f32 = 0.3;

struct StageState {
    transition: Transition,
    was_open: bool,
}

/// The view with the dialog on top. While open the view is locked; once closed the dialog can at most still be seen.
pub(crate) struct Stage<'a, M> {
    pub(crate) view: Element<'a, M>,
    /// The centered window without dimming, which the stage draws itself
    pub(crate) dialog: Element<'a, M>,
    pub(crate) open: bool,
}

impl<M> Widget<M, Theme, Renderer> for Stage<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<StageState>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(StageState {
            transition: Transition::new(self.open, OPEN_MS),
            was_open: self.open,
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.view), Tree::new(&self.dialog)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.view, &self.dialog]);
        let state = tree.state.downcast_mut::<StageState>();
        // A reopened dialog starts over, without the old focus
        if self.open && !state.was_open {
            tree.children[1] = Tree::new(&self.dialog);
        }
        state.was_open = self.open;
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let area = limits.max();
        let space = layout::Limits::new(area, area);
        let view = self.view.as_widget_mut().layout(&mut tree.children[0], renderer, &space);
        let dialog = self.dialog.as_widget_mut().layout(&mut tree.children[1], renderer, &space);
        layout::Node::with_children(area, vec![view, dialog])
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let mut places = layout.children();
        let (Some(v), Some(d)) = (places.next(), places.next()) else { return };
        if self.open {
            self.view
                .as_widget_mut()
                .operate(&mut tree.children[0], v, renderer, &mut WithoutFocus(operation));
            self.dialog.as_widget_mut().operate(&mut tree.children[1], d, renderer, operation);
        } else {
            self.view.as_widget_mut().operate(&mut tree.children[0], v, renderer, operation);
        }
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let transition = &mut tree.state.downcast_mut::<StageState>().transition;
            transition.follow(self.open, *now, if self.open { OPEN_MS } else { CLOSE_MS });
            if transition.running() {
                shell.request_redraw();
            }
        }
        let mut places = layout.children();
        let (Some(v), Some(d)) = (places.next(), places.next()) else { return };
        if !self.open {
            self.view
                .as_widget_mut()
                .update(&mut tree.children[0], event, v, cursor, renderer, clipboard, shell, viewport);
            return;
        }
        self.dialog
            .as_widget_mut()
            .update(&mut tree.children[1], event, d, cursor, renderer, clipboard, shell, viewport);
        // The view behind only receives what it needs to keep drawing and to release buttons
        if matches!(
            event,
            Event::Window(_) | Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::ButtonReleased(_))
        ) {
            self.view.as_widget_mut().update(
                &mut tree.children[0],
                event,
                v,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }
    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        let mut places = layout.children();
        let (Some(v), Some(d)) = (places.next(), places.next()) else {
            return mouse::Interaction::default();
        };
        if self.open {
            self.dialog.as_widget().mouse_interaction(&tree.children[1], d, cursor, viewport, renderer)
        } else {
            self.view.as_widget().mouse_interaction(&tree.children[0], v, cursor, viewport, renderer)
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut places = layout.children();
        let (Some(v), Some(d)) = (places.next(), places.next()) else { return };
        let behind = if self.open { mouse::Cursor::Unavailable } else { cursor };
        self.view.as_widget().draw(&tree.children[0], renderer, theme, style, v, behind, viewport);

        let state = tree.state.downcast_ref::<StageState>();
        let t = state.transition.progress();
        let Some(window) = d.children().next().map(|w| w.bounds()).filter(|_| t > 0.0) else {
            return;
        };
        let full = layout.bounds();
        let smoke = Colors::of(theme).smoke;
        renderer.with_layer(full, |r| {
            r.fill_quad(
                renderer::Quad {
                    bounds: full,
                    ..renderer::Quad::default()
                },
                smoke.scale_alpha(t),
            )
        });

        // The window starts a little larger and shrinks to its size
        let middle = window.center();
        let zoom =
            Transformation::translate(middle.x, middle.y) * Transformation::scale(1.0 + 0.05 * (1.0 - t)) * Transformation::translate(-middle.x, -middle.y);
        let look = crate::style::dialog(theme);
        let fill = solid(look.background.unwrap_or(Background::Color(Color::TRANSPARENT)));
        renderer.with_layer(full, |r| {
            r.with_transformation(zoom, |r| {
                if t < SURFACE {
                    let a = t / SURFACE;
                    let border = Border {
                        color: look.border.color.scale_alpha(a),
                        ..look.border
                    };
                    let shadow = Shadow {
                        color: look.shadow.color.scale_alpha(a),
                        ..look.shadow
                    };
                    r.fill_quad(
                        renderer::Quad {
                            bounds: window,
                            border,
                            shadow,
                            ..renderer::Quad::default()
                        },
                        fill.scale_alpha(a),
                    );
                    return;
                }
                self.dialog.as_widget().draw(&tree.children[1], r, theme, style, d, cursor, viewport);
                let rest = 1.0 - (t - SURFACE) / (1.0 - SURFACE);
                if rest > 0.001 {
                    let inner = window.shrink(1.0);
                    let round = Border {
                        radius: (style::RADIUS_LARGE - 1.0).into(),
                        ..Border::default()
                    };
                    r.with_layer(inner, |r| {
                        r.fill_quad(
                            renderer::Quad {
                                bounds: inner,
                                border: round,
                                ..renderer::Quad::default()
                            },
                            fill.scale_alpha(rest),
                        )
                    });
                }
            });
        });
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let mut places = layout.children();
        let (v, d) = (places.next()?, places.next()?);
        let mut trees = tree.children.iter_mut();
        let (view_tree, dialog_tree) = (trees.next()?, trees.next()?);
        if self.open {
            self.dialog.as_widget_mut().overlay(dialog_tree, d, renderer, viewport, translation)
        } else {
            self.view.as_widget_mut().overlay(view_tree, v, renderer, viewport, translation)
        }
    }
}
