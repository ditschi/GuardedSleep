//! Hub flows the core unit tests prove with parents that are trusted, lost or half proven
//! (`test_support`); the simulation and the integration tests cover the same flows end to end.

mod audio_tail;
mod baby_unit_invite;
mod baby_unit_invite_ends;
mod child_state;
mod child_state_edges;
mod child_state_removal;
mod default_reset;
mod gate_relation;
mod invite;
mod invite_edges;
mod invite_places;
mod local_gate_window;
mod loud_child;
mod manager;
mod own_listener;
mod per_link_gates;
mod probe;
mod re_report;
mod rejoin;
mod release;
mod remote_gate;
mod remote_gate_no_alert;
mod remote_gate_range;
mod remote_gate_rate;
mod remote_gate_same_alerts;
mod remote_gate_same_values;
mod remote_gate_trust;
mod remote_gate_window;
mod remove;
mod restart_seed;
mod row_status;
mod saved_name;
mod status;
mod tombstone;
mod waves;
