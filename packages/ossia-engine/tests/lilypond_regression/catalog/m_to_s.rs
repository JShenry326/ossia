fixture!(magnifyMusic_dots_beamlets, 1, 1, 14, "lyric", "beam");
fixture!(magnifyMusic_laissez_vibrer_ties, 2, 2, 28, "tied", "time");
fixture!(
    magnifyMusic_phrasing_slurs,
    1,
    1,
    28,
    "lyric",
    "beam",
    "slur"
);
fixture!(magnifyMusic_repeat_ties, 2, 2, 28, "tied", "time");
fixture!(magnifyMusic_slurs, 1, 1, 28, "lyric", "beam", "slur");
fixture!(magnifyMusic_stem_beam_spacing, 1, 1, 28, "lyric", "beam");
fixture!(
    magnifyMusic_tablature_double_stems,
    1,
    3,
    9,
    "lyric",
    "fret",
    "string"
);
fixture!(magnifyMusic_text_interface, 1, 3, 3);
fixture!(magnifyMusic_ties, 4, 4, 112, "lyric", "beam", "tied");
fixture!(magnifyStaff_dots_beamlets, 1, 2, 12, "lyric", "beam");
fixture!(magnifyStaff_dynamics, 1, 1, 1);
fixture!(magnifyStaff_staff_line_thickness, 1, 5, 5, "lyric");
fixture!(
    magnifyStaff_tablature_double_stems,
    1,
    3,
    9,
    "lyric",
    "fret",
    "string"
);
fixture!(mark_align_priority, 1, 5, 5);
fixture!(mark_align_staff_context, 1, 4, 4);
fixture!(mark_align_staff_group_context, 4, 16, 4);
fixture!(mark_length_direction, 1, 6, 12, "rehearsal");
fixture!(mark_tracking_context, 2, 8, 8, "rehearsal");
fixture!(mark_tracking_sequence, 2, 14, 14, "rehearsal");
fixture!(measure_counter, 1, 13, 43);
fixture!(measure_counter_broken, 1, 3, 12, warning = "layout");
fixture!(measure_counter_compressed_mmrest, 1, 14, 14);
fixture!(measure_counter_grace, 1, 2, 6, "grace", "beam");
fixture!(measure_counter_spacing_pair, 1, 6, 6);
fixture!(measure_counter_staff_padding, 1, 4, 8);
fixture!(measure_grouping, 1, 5, 14, "tied");
fixture!(measure_grouping_all_moments, 1, 5, 18, "beam");
fixture!(measure_spanner, 1, 6, 6);
fixture!(measure_spanner_spacing_pair, 1, 3, 3);
fixture!(merge_mmrest_numbers_engraver, 3, 42, 84);
fixture!(
    merge_rests_engraver,
    1,
    16,
    138,
    "beam",
    "tuplet",
    "slur",
    "wedge",
    "dynamics"
);
fixture!(merge_rests_magnify_staff, 2, 48, 112);
fixture!(metronome_mark_loose_column, 2, 2, 7, "beam");
fixture!(metronome_marking, 1, 4, 5);
fixture!(metronome_marking_align_order, 1, 2, 2);
fixture!(metronome_marking_break_align, 1, 8, 8, "rehearsal");
fixture!(metronome_marking_staff_group_context, 3, 12, 5);
fixture!(metronome_parenthesized, 1, 2, 2);
fixture!(metronome_precision, 1, 7, 7);
fixture!(metronome_text, 1, 19, 19);
fixture!(midi_drums, 1, 2, 24, "unpitched", "beam");
fixture!(midi_dynamics, 1, 4, 16, "wedge", "dynamics");
fixture!(
    midi_lyric_barcheck,
    1,
    5,
    11,
    "lyric",
    "beam",
    "slur",
    "tied"
);
fixture!(midi_notes, 2, 4, 16);
fixture!(midi_pedal, 1, 1, 16, "pedal", "beam");
fixture!(midi_scales, 1, 60, 240);
fixture!(midi_transposition, 1, 1, 1);
fixture!(midi_unisons, 2, 2, 8);
fixture!(mm_rests2, 1, 67, 67);
fixture!(modal_transforms, 1, 5, 40, "beam", "slur");
fixture!(monochords, 1, 4, 28, "beam");
fixture!(multi_measure_rest, 1, 43, 43);
fixture!(multi_measure_rest_center, 1, 22, 22);
fixture!(multi_measure_rest_center2, 1, 2, 5);
fixture!(
    multi_measure_rest_create_context,
    1,
    2,
    2,
    "repeat",
    "ending"
);
fixture!(multi_measure_rest_grace, 2, 10, 14, "grace");
fixture!(multi_measure_rest_instr_name, 1, 2, 2);
fixture!(multi_measure_rest_multi_staff_center, 2, 2, 2);
fixture!(multi_measure_rest_number_threshold, 1, 10, 10);
fixture!(multi_measure_rest_spacing, 1, 40, 40);
fixture!(multi_measure_rest_staff_position, 1, 1, 1);
fixture!(multi_measure_rest_standard, 1, 6, 6);
fixture!(multiple_time_sig_settings, 1, 4, 28, "beam");
fixture!(music_function, 1, 1, 2);
fixture!(music_function_end_spanners, 1, 1, 6, "wedge");
fixture!(music_function_incomplete, 1, 1, 4);
fixture!(music_function_post_event, 1, 3, 3, "dynamics");
fixture!(music_function_string_markup, 1, 1, 3);
fixture!(music_map, 1, 2, 12, "beam", "wedge");
fixture!(music_map_articulations, 1, 1, 1, "dynamics");
fixture!(nested_fill_lines, 1, 1, 1);
fixture!(newaddlyrics, 2, 4, 10, "lyric");
fixture!(non_centered_bar_lines, 1, 3, 3);
fixture!(non_empty_text, 1, 2, 4);
fixture!(note_head_aiken, 1, 27, 45);
fixture!(note_head_attachment_mixed, 1, 2, 16);
fixture!(note_head_chord, 1, 2, 17);
fixture!(note_head_chord_layout_set_staff_size, 1, 1, 6);
fixture!(note_head_direction, 1, 2, 6);
fixture!(note_head_funk, 1, 27, 45);
fixture!(note_head_harmonic, 1, 1, 8);
fixture!(note_head_harmonic_dotted, 1, 2, 6);
fixture!(note_head_harmonic_whole, 2, 6, 72);
fixture!(note_head_sacred_harp, 1, 27, 45);
fixture!(note_head_shape_minor, 1, 12, 24);
fixture!(note_head_solfa, 1, 27, 45);
fixture!(note_head_southern_harmony, 1, 27, 45);
fixture!(note_head_style, 1, 64, 160);
fixture!(note_head_walker, 1, 28, 59, "beam");
fixture!(note_line, 1, 4, 13, "glissando", "beam");
fixture!(notehead_height, 1, 1, 4);
fixture!(optional_args, 1, 5, 17, "beam");
fixture!(optional_material_bar, 1, 2, 5);
fixture!(optional_material_bracket_positions_override, 1, 1, 4);
fixture!(optional_material_breath, 1, 3, 6);
fixture!(ottava, 1, 7, 27, "octave-shift");
fixture!(ottava_broken, 1, 6, 10, "octave-shift");
fixture!(ottava_edge, 1, 4, 16, "octave-shift");
fixture!(ottava_explicit_text, 1, 3, 3, "octave-shift");
fixture!(ottava_per_voice, 1, 2, 13, "octave-shift", "tied");
fixture!(ottava_skip, 1, 3, 2, "octave-shift");
fixture!(palm_mute, 2, 8, 68, "fret", "string", "beam");
fixture!(parallelmusic_partial, 2, 6, 13, "beam");
fixture!(parenthesize, 1, 1, 4);
fixture!(parenthesize_breakable, 1, 2, 2);
fixture!(parenthesize_horizontal_placement, 1, 1, 2);
fixture!(parenthesize_horizontal_spacing_tight, 1, 1, 3);
fixture!(parenthesize_laissezvibrer, 1, 1, 1, "tied", "time");
fixture!(parenthesize_markup, 1, 2, 8);
fixture!(parenthesize_notes_accidentals, 1, 1, 2);
fixture!(parenthesize_singlenotes_chords_rests, 1, 4, 19, "dynamics");
fixture!(parenthesize_spanners, 1, 24, 25, "wedge");
fixture!(parenthesize_time_based, 1, 3, 3);
fixture!(partial_no_create_context, 1, 2, 5);
fixture!(pedal_bracket, 1, 8, 35, "arpeggiate", "pedal", "beam");
fixture!(persian_accidental_glyphs, 1, 4, 16);
fixture!(phrasing_slur_dash, 1, 8, 32, "slur");
fixture!(phrasing_slur_slur_avoid, 1, 2, 16, "beam", "slur");
fixture!(polymetric_time_with_in_voice, 2, 4, 48, "beam");
fixture!(quote, 3, 3, 16, "beam", "dynamics");
fixture!(quote_during, 3, 3, 16, "beam", "dynamics");
fixture!(quote_overrides, 2, 4, 20, "grace", "slur");
fixture!(quote_transposition, 2, 2, 12, "beam");
fixture!(r#break, 1, 6, 6);
fixture!(rehearsal_mark_align, 1, 4, 4);
fixture!(rehearsal_mark_direction, 2, 2, 2, "rehearsal");
fixture!(rehearsal_mark_formatters, 1, 18, 18, "rehearsal");
fixture!(relative, 1, 8, 20);
fixture!(remove_empty_context_mod, 1, 2, 2);
fixture!(remove_empty_staves_dynamics, 1, 1, 1);
fixture!(remove_empty_staves_with_rests, 2, 6, 6);
fixture!(remove_layer_symbol, 5, 130, 400);
fixture!(repeat_line_break, 1, 7, 7, "repeat", "ending");
fixture!(repeat_tie, 1, 1, 7, "tied", "time");
fixture!(repeat_tie_parenthesize, 1, 1, 1, "tied", "time");
fixture!(
    repeat_tremolo_one_note_articulation,
    1,
    2,
    6,
    "tremolo",
    "dynamics"
);
fixture!(repeat_unfold_all, 1, 6, 9, "repeat", "ending");
fixture!(repeat_unfold_tremolo, 1, 4, 40, "beam");
fixture!(repeat_volta_body_simultaneous, 1, 1, 1, "repeat");
fixture!(repeat_volta_initial_grace, 1, 1, 2, "grace", "repeat");
fixture!(repeat_volta_one_alternative, 1, 3, 3, "repeat", "ending");
fixture!(repeat_volta_skip_alternatives, 1, 4, 4, "repeat", "ending");
fixture!(rest, 1, 6, 26);
fixture!(rest_avoid_note, 1, 1, 13, "beam");
fixture!(rest_collision_beam, 1, 1, 6, "beam");
fixture!(rest_collision_beam_note, 1, 1, 6, "beam");
fixture!(rest_collision_beam_quantized, 1, 1, 16, "beam");
fixture!(rest_collision_beam_restdir, 1, 1, 6, "beam");
fixture!(rest_collision_note_duration, 1, 2, 14);
fixture!(rest_on_nonstandard_staff, 5, 640, 730);
fixture!(rest_pitch, 1, 2, 15, "beam");
fixture!(rest_pitched_beam, 1, 1, 4, "beam");
fixture!(rest_polyphonic, 1, 2, 20);
fixture!(
    retrograde,
    1,
    3,
    24,
    "glissando",
    "tremolo",
    "beam",
    "slur",
    "tied",
    "wedge"
);
fixture!(
    script_accidental_collision,
    1,
    24,
    24,
    "fermata",
    "soft-accent"
);
fixture!(script_center_seconds, 1, 1, 4);
fixture!(script_collision, 1, 1, 6);
fixture!(script_horizontal_slur, 1, 2, 8, "slur", "fingering");
fixture!(script_shift, 1, 1, 4);
fixture!(script_shift_staccato, 1, 2, 8);
fixture!(script_stack_horizontal, 1, 1, 2, "arpeggiate", "fingering");
fixture!(script_stack_order, 1, 2, 8);
fixture!(script_stacked, 1, 1, 1);
fixture!(script_stem_tremolo, 1, 3, 3, "tremolo", "dynamics");
fixture!(script_tie_collision, 1, 17, 41, "tied");
fixture!(section_label_style, 2, 8, 9, "repeat");
fixture!(shape_other_curves, 1, 12, 26, "beam", "tied", "time");
fixture!(skip_music, 1, 4, 2);
fixture!(skip_of_length, 2, 16, 16, "tied");
fixture!(skiptypesetting_all_true, 1, 1, 1);
fixture!(skiptypesetting_multimeasurerest, 1, 3, 5);
fixture!(skiptypesetting_show_last, 1, 6, 6);
fixture!(skiptypesetting_tuplet, 1, 3, 14, "tuplet");
fixture!(slur_avoid, 1, 1, 2, "slur", "fermata");
fixture!(slur_clef, 1, 3, 4, "slur");
fixture!(slur_cross_staff, 1, 10, 35, "slur");
fixture!(slur_cross_staff_beam, 1, 1, 8, "beam", "slur");
fixture!(slur_dash, 1, 8, 32, "slur");
fixture!(slur_dot_collision, 1, 1, 2, "slur");
fixture!(slur_double, 1, 1, 8, "slur");
fixture!(slur_dynamics, 1, 2, 8, "slur", "wedge", "dynamics");
fixture!(slur_extreme, 1, 3, 36, "beam", "slur");
fixture!(slur_flag, 1, 1, 2, "slur");
fixture!(slur_grace, 1, 3, 15, "grace", "slur");
fixture!(slur_height_capping, 1, 2, 16, "beam", "slur");
fixture!(slur_inspect_quants, 1, 1, 4, "slur");
fixture!(slur_manual, 1, 1, 3, "slur");
fixture!(slur_nice, 1, 10, 30, "slur");
fixture!(slur_no_stem, 1, 1, 4, "slur");
fixture!(slur_rest, 1, 2, 9, "slur");
fixture!(slur_script, 1, 2, 8, "slur");
fixture!(slur_script_inside, 1, 2, 6, "slur");
fixture!(slur_shift_region, 1, 1, 4, "tuplet", "slur");
fixture!(slur_stroke_fingering_inside, 1, 2, 8, "slur");
fixture!(slur_symmetry, 2, 8, 56, "beam", "slur");
fixture!(slur_tie_control_points, 1, 2, 3, "slur", "tied");
fixture!(slur_tilt, 1, 3, 16, "beam", "slur");
fixture!(slur_tuplet, 1, 1, 3, "tuplet", "slur");
fixture!(
    slur_vertical_skylines,
    1,
    6,
    13,
    "beam",
    "slur",
    "tied",
    "dynamics"
);
fixture!(slur_vestigial_outside_staff_callback, 1, 1, 4, "slur");
fixture!(spacing_accidental, 1, 2, 12, "beam");
fixture!(spacing_accidental_rest, 1, 1, 3);
fixture!(spacing_accidental_staffs, 2, 2, 12, "beam");
fixture!(spacing_accidental_stretch, 1, 2, 12, "beam");
fixture!(spacing_accidental_tie, 1, 8, 29, "beam", "tied");
fixture!(spacing_bar_accidental, 1, 3, 4);
fixture!(spacing_bar_arpeggio, 1, 2, 3, "arpeggiate");
fixture!(spacing_bar_stem, 1, 3, 2);
fixture!(spacing_bar_whole_measure, 1, 6, 4);
fixture!(spacing_clef_first_note, 2, 2, 8, "beam");
fixture!(spacing_correction_accidentals, 1, 1, 4, "beam");
fixture!(spacing_empty_bar, 1, 11, 44);
fixture!(spacing_end_of_line, 1, 4, 8);
fixture!(spacing_ended_voice, 1, 1, 9);
fixture!(spacing_folded_clef, 2, 2, 9, "beam");
fixture!(spacing_folded_clef2, 2, 2, 6);
fixture!(spacing_folded_clef_cross_staff, 1, 1, 2, "beam");
fixture!(spacing_grace, 1, 1, 19, "grace", "beam");
fixture!(spacing_grace_duration, 1, 1, 7, "grace", "beam");
fixture!(spacing_horizontal_skyline, 1, 2, 9, "tied");
fixture!(
    spacing_horizontal_skyline_grace,
    1,
    2,
    6,
    "arpeggiate",
    "grace",
    "slur"
);
fixture!(spacing_knee, 1, 2, 12, "beam");
fixture!(spacing_knee_compressed, 1, 3, 48, "beam");
fixture!(spacing_loose_grace, 2, 2, 16, "grace", "beam");
fixture!(
    spacing_loose_grace_linebreak,
    1,
    1,
    10,
    "grace",
    warning = "layout"
);
fixture!(spacing_loose_polyphony, 1, 1, 6, "beam", "tuplet");
fixture!(spacing_mark_width, 1, 1, 1);
fixture!(spacing_measure_length, 1, 2, 2);
fixture!(spacing_multi_tuplet, 2, 2, 18, "beam", "tuplet");
fixture!(spacing_non_adjacent_columns1, 1, 1, 13, "beam");
fixture!(spacing_non_adjacent_columns2, 1, 1, 12, "beam");
fixture!(spacing_note_flags, 1, 1, 8, "beam");
fixture!(spacing_packed, 1, 2, 5, "beam");
fixture!(spacing_pair_omitted_item, 1, 1, 1);
fixture!(spacing_paper_column_padding, 1, 1, 2);
fixture!(spacing_proportional, 2, 4, 15, "beam", "tuplet");
fixture!(spacing_ragged_last, 1, 20, 20);
fixture!(spacing_rest, 1, 1, 7);
fixture!(spacing_section, 1, 5, 16, "beam");
fixture!(spacing_short_notes, 1, 5, 16, "beam");
fixture!(spacing_space_to_barline, 1, 5, 9);
fixture!(spacing_stem_bar, 1, 2, 4, "beam");
fixture!(spacing_stem_direction, 1, 1, 16);
fixture!(spacing_stem_same_direction, 1, 1, 20, "beam");
fixture!(spacing_stick_out, 1, 3, 3);
fixture!(
    spacing_strict_notespacing,
    2,
    4,
    18,
    "grace",
    "beam",
    "tuplet"
);
fixture!(spacing_strict_spacing_grace, 2, 2, 20, "grace", "beam");
fixture!(spacing_to_grace, 1, 4, 18, "grace", "beam");
fixture!(spacing_uniform_stretching, 2, 2, 21, "beam", "tuplet");
fixture!(span_bar_allow_span_bar, 2, 16, 112, "lyric", "beam");
fixture!(
    span_bar_articulation,
    1,
    3,
    9,
    "beam",
    "slur",
    "soft-accent"
);
fixture!(span_bar_spacing, 1, 3, 37, "beam");
fixture!(staccato_pos, 1, 10, 49, "beam");
fixture!(staff_add_at_linebreak, 2, 6, 4);
fixture!(staff_halfway, 1, 2, 6);
fixture!(staff_highlight_score, 2, 2, 2);
fixture!(staff_highlight_staffgroup, 2, 12, 62, "beam", "tied");
fixture!(staff_highlight_start_end, 1, 5, 22, "beam");
fixture!(staff_ledger_positions_dotted_notes, 1, 5, 15, "tied");
fixture!(staff_line_positions, 1, 2, 6);
fixture!(
    staff_mixed_size,
    2,
    6,
    24,
    "beam",
    "tuplet",
    "slur",
    "wedge",
    "dynamics"
);
fixture!(staff_online_symbol_absence, 1, 2, 5, "tied");
fixture!(staff_ossia_end_at_time_change, 2, 6, 4);
fixture!(staff_tweak, 2, 2, 12, "beam");
fixture!(stanza_number, 1, 1, 4, "lyric");
fixture!(stem_direction, 1, 1, 5, "beam", "slur", "tied");
fixture!(stem_direction_context, 1, 3, 12);
fixture!(stem_direction_context_bar_lines, 1, 4, 6, "repeat");
fixture!(stem_direction_context_pause, 1, 3, 18);
fixture!(stem_length, 1, 1, 5);
fixture!(stem_mensural, 1, 10, 80, "beam");
fixture!(stem_pure_height_beamed, 1, 1, 8, "beam");
fixture!(stem_shorten, 1, 6, 26);
fixture!(stem_stemlet, 1, 1, 6, "beam");
fixture!(stem_stemlet_whole, 1, 1, 1);
fixture!(stem_tremolo_cross_staff_beam, 1, 1, 8, "tremolo", "beam");
fixture!(stem_tremolo_forced_dir, 1, 1, 2, "tremolo");
fixture!(stem_tremolo_note_collision, 1, 1, 5, "tremolo", "grace");
fixture!(stem_tremolo_note_column, 1, 1, 8, "tremolo");
fixture!(stem_tremolo_position, 1, 2, 18, "tremolo", "beam");
fixture!(stem_tremolo_staff_space, 2, 4, 14, "tremolo", "beam");
fixture!(stems_clash_between_staves, 2, 2, 5);
fixture!(string_number, 1, 1, 10, "fingering");
fixture!(string_number_around_slur, 1, 2, 5, "slur");
fixture!(string_number_no_stencil, 1, 2, 8);
fixture!(string_number_styles, 1, 2, 4);
fixture!(stroke_fingering_no_stencil, 1, 2, 8);
