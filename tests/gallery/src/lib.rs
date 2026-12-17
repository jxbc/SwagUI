pub mod widget_probe {
    include!(concat!(env!("OUT_DIR"), "/widget-probe.rs"));
}

pub mod event_probe {
    include!(concat!(env!("OUT_DIR"), "/event-probe.rs"));
}

pub mod form_probe {
    include!(concat!(env!("OUT_DIR"), "/form-probe.rs"));
}
