// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

//! Displaying a variable length list is achieved using a [Vec] `FlexSequence`.

use winit::error::EventLoopError;
use xilem::view::{Axis, MainAxisAlignment, button, flex, prose, virtual_scroll};
use xilem::{EventLoop, WidgetView, WindowOptions, Xilem};

#[derive(Default)]
struct AppState {
    count: usize,
}

fn app_logic(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    flex((
        // Even when a `Vec` is used for the children, other widgets can be included by putting them in a
        // tuple of children alongside the vector.
        button("more", |appstate: &mut AppState| appstate.count += 1),
        virtual_scroll(
            0..state.count as i64,
            |_state: &mut AppState, idx: i64| {
                prose(format!("🔒💬 item #{idx} Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam erat, sed diam voluptua. At vero eos et accusam et justo duo dolores et ea rebum. Stet clita kasd gubergren, no sea takimata sanctus est Lorem ipsum dolor sit amet. Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam erat, sed diam voluptua. At vero eos et accusam et justo duo dolores et ea rebum. Stet clita kasd gubergren, no sea takimata sanctus est Lorem ipsum dolor sit amet."))
            }
        ),
        button("less", |appstate: &mut AppState| appstate.count -= 1),
    ))
    .direction(Axis::Vertical) // Top to Bottom
    // We can control alignment of the elements in the flexbox
    .main_axis_alignment(MainAxisAlignment::Start) // Aligned to the left
}

fn main() -> Result<(), EventLoopError> {
    let app = Xilem::new_simple(AppState::default(), app_logic, WindowOptions::new("Lists"));
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}
