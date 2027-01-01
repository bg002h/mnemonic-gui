//! Every integration test of this package, as modules of one program: one
//! program per file cost a linked copy of nearly the whole GUI for each.
//! Run one former file with `cargo nextest run --test all <module>::`.
//! nextest runs each test in its own process; the tests rely on that (they set
//! environment variables and the current folder), so do not run this program
//! with `cargo test`.
//! `every_file_is_listed` fails for a file in this folder with no `mod` line.
//!
//! A new test file goes here, as a module. These stay programs of their own in
//! `tests/`:
//! - `lookalike_residue.rs` installs its own global allocator.
//! - `secret_channels_t2.rs`, `secret_channels_t3prime.rs`,
//!   `secret_channels_t7.rs`: the OS gate (`os_gate.py`, T10) asks for a CI
//!   step that names each of them with `--test` and has no name filter
//!   (`channel_policy.json`, `real_binary_test_targets`).
//! - `secret_file_read.rs`: the Windows release job builds and runs it alone,
//!   and much of the rest is not written for Windows.

// Helpers, declared once. Their folders stay in `tests/`, beside their data.
#[path = "../hunt_common/mod.rs"]
mod hunt_common;
#[path = "../one_click_common/mod.rs"]
mod one_click_common;
#[path = "../secret_channels_common/mod.rs"]
mod secret_channels_common;
#[path = "../tutorial/mod.rs"]
mod tutorial;
#[path = "../ui_harness/mod.rs"]
mod ui_harness;

mod archetype_form;
mod archetype_schema_mirror;
mod argv_assembler;
mod argv_assembler_disabled_suppression;
mod argv_assembler_slot;
mod argv_assembler_visibility;
mod build_descriptor_schema;
mod bundle_restore_independent_oracle;
mod canonicity_classifier;
mod canonicity_drift;
mod card_intake;
mod card_intake_realcli;
mod card_intake_widget;
#[cfg(target_os = "linux")]
mod child_dies_with_window;
mod codex_gui_child_argv_env;
mod codex_gui_output_private;
mod codex_gui_process_memory;
mod codex_gui_public_composite_differential;
mod codex_gui_undo_scrub;
mod conditional_visibility;
mod convert_node_dropdowns;
mod copy_command;
mod default_form_state;
mod descriptor_non_canonical_default_path_notice;
mod detect_all_identity;
mod dropdown_id_salt;
mod every_file_is_listed;
mod exit_badge;
#[cfg(unix)]
mod exit_scheme;
mod export_wallet_template_none;
mod f5_nested_argv;
mod f679_argv_secret_admission;
mod f6_address_of_xpub_infer;
#[cfg(target_os = "linux")]
mod fd_ref;
#[cfg(target_os = "linux")]
mod first_address;
mod fold1_review;
mod form_controls;
mod form_help;
mod g1_cli_version_gate;
mod greyout_stdin_toggles_v0_37_0;
mod gui_form_snapshots;
mod gui_mk_encode_order;
#[cfg(feature = "gui")]
mod gui_own_exit_codes;
mod gui_render_emit;
mod gui_render_faithfulness;
mod gui_schema_conditional_drift;
mod gui_select_copy_secret;
mod gui_tutorial_snapshots;
#[cfg(target_os = "linux")]
mod gui_version_every_run;
mod h3_minikey_paste_warn;
mod h3_minikey_secret_surfaces;
mod half_a_minors_1226;
mod help_texts_1226;
mod hint_text_defaults;
mod hunt_f1_shown_value;
#[cfg(target_os = "linux")]
mod hunt_f2_empty_rows;
#[cfg(target_os = "linux")]
mod hunt_f3_stale_result;
mod hunt_f4_watch_only_card;
#[cfg(target_os = "linux")]
mod hunt_f5_confirm_window;
#[cfg(target_os = "linux")]
mod hunt_m1_convert_path;
mod identity_probe;
mod journey_b_presets;
mod journey_c1_kind_value;
mod journey_c1_one_judge;
mod journey_c1_public_draft;
#[cfg(unix)]
mod journey_c1_unwritable_draft;
mod journey_c2_path_family;
mod journey_experts_notice;
mod journey_i11_mr_network;
mod journey_i1_long_preview;
mod journey_i1_run_bar;
mod journey_i3_i5_notices;
mod journey_i4_copy_anyway;
#[cfg(target_os = "linux")]
mod journey_i6_result_gone;
mod journey_i7_paste_cards;
mod journey_i7_paste_note;
mod journey_i7_secret_in_lines;
mod journey_i7_secret_in_pieces;
mod journey_i8_i9_typing;
mod journey_m4_signs;
mod kittest_import_wallet_form;
mod manual_anchor_coverage;
mod md1_keyed_cards_realcli;
mod md_allow_invalid_miniscript_confirm;
mod ms_language_not_preset;
mod network_rule_gui_managed;
mod newest_programs_1225;
mod no_language_preset;
mod no_swap;
mod non_canonical_descriptor_account_pin;
#[cfg(target_os = "linux")]
mod not_in_the_command;
mod number_max_from_slot_count;
#[cfg(target_os = "linux")]
mod one_click;
#[cfg(target_os = "linux")]
mod one_click_realcli;
#[cfg(target_os = "linux")]
mod one_click_vm;
#[cfg(target_os = "linux")]
mod one_click_window;
#[cfg(unix)]
mod out_existing_table;
mod out_replace_forms;
mod out_replace_question;
mod output_pane_masking;
mod part_b_forms;
mod paste_warn_wiring_v0_40_0;
mod path_detect;
mod path_picker_browse;
mod persist_redaction_v0_34_0;
mod persist_rule_a_bounds;
mod persist_typing_prefixes;
mod persistence;
mod persistence_autosave_v0_36_0;
mod persistence_env_seam;
mod persistence_wiring_v0_35_0;
mod pin_coherence;
#[cfg(target_os = "linux")]
mod prerelease_a_1225;
#[cfg(target_os = "linux")]
mod prerelease_b_1225;
#[cfg(target_os = "linux")]
mod probe_env;
mod r7_no_auto_repair_removal;
mod readme_pin_coherence;
mod repeating_rows;
mod repeating_secret_rows;
mod restore_from_secret_node;
mod restore_template_none;
#[cfg(target_os = "linux")]
mod review_batch_1226;
#[cfg(target_os = "linux")]
mod review_gui_111;
mod run_holder_zeroize;
#[cfg(target_os = "linux")]
mod run_notes;
mod run_wait_note;
#[cfg(target_os = "linux")]
mod runner_descriptors;
mod runner_integration;
mod schema_mirror;
mod schema_mirror_defaults_drift;
mod schema_mirror_secret_drift;
mod secmn_gui_1;
mod secmn_gui_2_tree_private;
mod secret_channels_t1;
mod secret_channels_t10;
mod secret_channels_t6;
mod secret_channels_t8;
mod secret_channels_t9;
mod secret_drift_tabs;
mod secret_file_realcli;
mod secret_file_widget;
mod secret_flips_v0_33_0;
mod secret_mask_preview_v0_39_0;
mod secret_output;
mod secret_reveal_toggle;
mod secret_taxonomy_pin;
mod secrets;
mod seed_place;
mod seed_visible;
#[cfg(target_os = "linux")]
mod shown_is_sent;
mod slot_editor_contiguity;
mod slot_editor_path_hint_text;
mod slot_secret_mask_v0_38_0;
mod spec_nodes_mirror;
mod spike_widget_drivers;
mod stdin_field_ui;
mod stdin_secret_planner;
mod tabs_basics;
mod tabs_bitcoin_cli;
mod tabs_conditional;
mod tabs_exit_badge;
mod tabs_mr_seats;
mod tabs_never_persist;
mod tabs_schema;
mod tree_form;
mod tree_key_marker;
mod tree_path_parity;
mod tree_round_trip;
mod ui_harness_i1_roundtrip;
mod ui_harness_i2_conditional;
mod ui_harness_i3_secret_nopersist;
mod ui_harness_i4_realcli;
mod ui_harness_sweep;
mod wallet_tie;
mod widget_help_icon;
mod widget_interaction;
mod widget_secret;
mod widget_secret_mask_cycle15g;
mod widget_unset_sentinel;
mod wire_shape_snapshot;
mod xpub_search_address_of_seed;
mod xpub_search_schema_mirror;
mod xpub_search_widgets;
