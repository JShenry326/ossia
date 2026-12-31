fixture!(dead_notes, 3, 12, 84, "fret", "string", "beam");
fixture!(divisi_staves, 3, 150, 800);
fixture!(dodecaphonic_no_repeat_partial, 1, 1, 4, "beam");
fixture!(dot_column_note_collision, 1, 3, 15);
fixture!(dot_column_rest_collision, 1, 1, 16, "beam");
fixture!(dot_column_vertical_positioning, 1, 1, 4, "beam");
fixture!(dot_dot_count_override, 1, 2, 7);
fixture!(dot_flag_collision, 1, 1, 8);
fixture!(dot_rest_beam_trigger, 1, 1, 8, "beam");
fixture!(dot_rest_horizontal_spacing, 1, 1, 2);
fixture!(dot_up_voice_collision, 1, 1, 3);
fixture!(dots, 1, 5, 28);
fixture!(duration_identifier_compressed, 1, 2, 4);
fixture!(duration_line_at_line_break, 2, 8, 4, "glissando");
fixture!(duration_line_break_align_group, 3, 36, 24);
fixture!(duration_line_magnified_staff, 5, 30, 180);
fixture!(duration_line_start_stop, 1, 14, 47, "arpeggiate");
fixture!(duration_line_styles, 1, 14, 14);
fixture!(duration_line_thickness_staff_sizes, 9, 243, 243);
fixture!(duration_line_tie, 1, 8, 8, "tied");
fixture!(dynamics_alignment_autobreak, 1, 6, 6, "wedge", "dynamics");
fixture!(dynamics_alignment_breaker, 1, 6, 6, "wedge", "dynamics");
fixture!(
    dynamics_alignment_breaker_linebreak,
    1,
    6,
    6,
    "wedge",
    "dynamics"
);
fixture!(
    dynamics_alignment_breaker_order,
    1,
    8,
    8,
    "wedge",
    "dynamics"
);
fixture!(
    dynamics_alignment_breaker_subsequent_spanner,
    1,
    4,
    4,
    "wedge",
    "dynamics"
);
fixture!(dynamics_alignment_no_line, 1, 4, 10, "wedge", "dynamics");
fixture!(
    dynamics_alignment_no_line_linebreak,
    1,
    2,
    4,
    "wedge",
    "dynamics"
);
fixture!(dynamics_broken_hairpin, 1, 5, 5, "wedge");
fixture!(dynamics_context_textspan, 2, 4, 4);
fixture!(dynamics_custom_text_spanner_postfix, 1, 4, 16, "wedge");
fixture!(dynamics_empty, 1, 1, 4, "pedal", "wedge", "dynamics");
fixture!(dynamics_glyphs, 1, 8, 8, "wedge", "dynamics");
fixture!(
    dynamics_hairpin_endpoint_alignment,
    1,
    49,
    98,
    "wedge",
    "dynamics"
);
fixture!(dynamics_hairpin_length, 1, 3, 10, "wedge", "dynamics");
fixture!(dynamics_line, 1, 8, 8, "wedge", "dynamics");
fixture!(dynamics_outside_staff_priority, 1, 1, 1);
fixture!(dynamics_rest_positioning, 1, 2, 4, "dynamics");
fixture!(dynamics_text_dynamics_context, 1, 4, 32, "dynamics");
fixture!(dynamics_text_left_text_alignment, 1, 2, 8, "wedge");
fixture!(dynamics_text_right_padding, 1, 1, 4, "wedge", "dynamics");
fixture!(
    dynamics_text_spanner_abs_dynamic,
    1,
    1,
    4,
    "wedge",
    "dynamics"
);
fixture!(dynamics_text_spanner_padding, 1, 2, 8, "wedge");
fixture!(dynamics_text_spanner_postfix, 1, 5, 20, "wedge");
fixture!(dynamics_unbound_hairpin, 1, 1, 1, "wedge");
fixture!(easy_notation, 1, 5, 9);
fixture!(easy_notation_accidentals, 1, 2, 6);
fixture!(empty_chord, 1, 3, 16, "beam", "slur", "wedge", "dynamics");
fixture!(ferneyhough_hairpins, 2, 24, 96, "wedge", "dynamics");
fixture!(figured_bass_durations, 1, 2, 8);
fixture!(figured_bass_ignore_rest, 1, 3, 12);
fixture!(figured_bass_script, 1, 1, 5);
fixture!(figured_bass_staff, 1, 1, 5);
fixture!(finger_chords, 1, 2, 32, "fingering");
fixture!(finger_chords_accidental, 1, 4, 33, "fingering");
fixture!(finger_chords_dot, 1, 2, 16, "fingering");
fixture!(finger_chords_order, 1, 1, 14, "fingering");
fixture!(
    finger_glide_spanner,
    1,
    2,
    22,
    "beam",
    "tuplet",
    "fingering"
);
fixture!(finger_glide_spanner_id, 1, 2, 10, "fingering");
fixture!(
    finger_glide_spanner_line_break_styles,
    11,
    44,
    44,
    "fingering"
);
fixture!(
    finger_glide_spanner_nested_line_break,
    1,
    8,
    14,
    "fingering"
);
fixture!(finger_glide_spanner_styles, 1, 9, 18, "fingering");
fixture!(fingering_adjacent_note_chord, 1, 3, 18, "fingering");
fixture!(fingering_adjacent_note_chord_new, 1, 6, 36, "fingering");
fixture!(fingering_column, 1, 2, 19, "fingering");
fixture!(fingering_column_snap_radius, 1, 1, 6, "fingering");
fixture!(fingering_cross_staff, 1, 1, 16, "beam", "fingering");
fixture!(fingering_directions, 1, 6, 12, "lyric", "fingering");
fixture!(fingering_no_stencil, 1, 2, 8, "fingering");
fixture!(fingering_y_offset_new, 1, 1, 3, "fingering");
fixture!(flageolet, 1, 1, 2);
fixture!(flags_in_scheme, 1, 2, 24, "grace", "slur");
fixture!(flags_straight, 1, 3, 36, "grace", "slur");
fixture!(flags_straight_stockhausen_boulez, 1, 2, 11, "grace", "slur");
fixture!(follow_voice_break, 1, 2, 2);
fixture!(follow_voice_consecutive, 1, 1, 4);
fixture!(
    fret_diagrams_capo,
    1,
    2,
    2,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_dot_color,
    1,
    4,
    16,
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_dots,
    1,
    6,
    6,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_fingering,
    1,
    8,
    8,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_fret_label,
    1,
    4,
    4,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_landscape,
    1,
    4,
    4,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_left_handed,
    1,
    6,
    6,
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_opposing_landscape,
    1,
    4,
    4,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_string_frets,
    1,
    2,
    2,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_string_thickness,
    1,
    5,
    5,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fret_diagrams_xo_label,
    1,
    3,
    3,
    "harmony",
    warning = "text without a plain-text representation"
);
fixture!(
    fretboard_chordchanges,
    1,
    8,
    36,
    "harmony",
    "fret",
    "string"
);
fixture!(glissando, 1, 3, 17, "glissando", "beam");
fixture!(glissando_accidental, 1, 11, 19, "glissando");
fixture!(glissando_broken, 1, 2, 2, "glissando");
fixture!(glissando_broken_multiple, 1, 10, 4, "glissando", "dynamics");
fixture!(glissando_chord_linebreak, 1, 2, 14, "glissando");
fixture!(glissando_cross_staff, 1, 2, 3, "glissando");
fixture!(glissando_cross_staff_broken, 1, 3, 3, "glissando");
fixture!(
    glissando_cross_staff_broken_several_systems,
    1,
    5,
    3,
    "glissando"
);
fixture!(glissando_dots, 1, 6, 16, "glissando");
fixture!(glissando_index, 1, 3, 6, "glissando");
fixture!(glissando_no_break, 1, 31, 61, "glissando");
fixture!(glissando_stencil_align_dir_y, 1, 2, 2, "glissando");
fixture!(grace, 1, 2, 23, "grace", "beam", "tuplet", "slur", "fermata");
fixture!(
    grace_alternative,
    1,
    4,
    17,
    "grace",
    "beam",
    "repeat",
    "ending"
);
fixture!(grace_auto_beam, 1, 1, 20, "grace", "beam");
fixture!(
    grace_auto_beam_engraver,
    2,
    20,
    140,
    "grace",
    "beam",
    "fermata"
);
fixture!(grace_bar_line, 1, 2, 4, "grace", "beam");
fixture!(grace_bar_number, 1, 2, 3, "grace");
fixture!(grace_beam, 1, 1, 12, "grace", "beam");
fixture!(grace_direction_polyphony, 1, 1, 3, "grace");
fixture!(grace_end, 1, 1, 3, "grace", "beam", warning = "grace");
fixture!(grace_music_override, 1, 1, 4, "grace");
fixture!(grace_nest1, 1, 1, 3, "grace");
fixture!(grace_nest2, 1, 1, 5, "grace");
fixture!(grace_nest3, 1, 3, 5, "grace");
fixture!(grace_nest4, 1, 1, 4, "grace");
fixture!(grace_nest5, 1, 1, 3, "grace");
fixture!(grace_staff_length, 1, 2, 5, "grace");
fixture!(grace_start, 1, 2, 6, "grace", "beam");
fixture!(grace_start_context, 5, 25, 9, "grace", "slur");
fixture!(grace_stem_length, 1, 1, 10, "grace", "beam");
fixture!(grace_stems, 1, 1, 5, "grace", "beam");
fixture!(grace_sync, 3, 3, 12, "grace", "beam", "slur");
fixture!(grace_unfold_repeat, 1, 10, 50, "grace");
fixture!(grace_volta_repeat, 1, 2, 8, "grace", "beam", "repeat");
fixture!(grace_volta_repeat_merge_barline, 1, 2, 3, "grace", "repeat");
fixture!(hairpin_arpeggio, 1, 1, 4, "arpeggiate", "wedge");
fixture!(hairpin_barline_break, 1, 4, 4, "wedge");
fixture!(hairpin_circled, 2, 30, 34, "wedge");
fixture!(hairpin_clef, 1, 2, 8, "wedge");
fixture!(hairpin_dashed, 1, 3, 7, "wedge");
fixture!(hairpin_key_signature, 1, 2, 8, "wedge");
fixture!(hairpin_neighboring_span_dynamics, 1, 6, 12, "wedge");
fixture!(hairpin_shorten_pair, 1, 8, 12, "tied", "wedge");
fixture!(hairpin_shorten_pair_circled_tip, 2, 12, 20, "tied", "wedge");
fixture!(hairpin_span_bar, 3, 9, 64, "wedge");
fixture!(hairpin_to_barline, 1, 2, 3, "wedge");
fixture!(hairpin_to_barline_mark, 1, 2, 5, "wedge");
fixture!(hairpin_to_rest, 1, 1, 2, "wedge", "dynamics");
fixture!(hara_kiri_alive_with, 2, 6, 9);
fixture!(hara_kiri_drumstaff, 3, 12, 24, "unpitched");
fixture!(hara_kiri_keep_previous_settings, 3, 12, 24);
fixture!(hara_kiri_staff, 1, 4, 24);
fixture!(hara_kiri_stanza_number, 1, 2, 6, "lyric", "beam");
fixture!(hara_kiri_tabstaff, 1, 4, 24, "fret", "string");
fixture!(harp_pedals_tweaking, 1, 3, 3);
fixture!(incipit, 1, 2, 5);
fixture!(incipit_modern, 1, 1, 4);
fixture!(incipit_other_context, 5, 10, 25);
fixture!(instrument_cue_name, 1, 3, 4);
fixture!(instrument_name_dynamic, 1, 6, 6, "wedge");
fixture!(instrument_name_groups, 8, 8, 10);
fixture!(instrument_name_hara_kiri, 1, 2, 2);
fixture!(instrument_name_markup, 1, 2, 2);
fixture!(instrument_name_partial, 1, 2, 2);
fixture!(instrument_name_volta, 1, 3, 3, "repeat", "ending");
fixture!(instrument_name_x_align, 3, 6, 6);
fixture!(key_signature_padding, 1, 1, 1);
fixture!(key_signature_scordatura, 1, 1, 8, "beam");
fixture!(key_signature_scordatura_persist, 1, 2, 8);
fixture!(key_signature_space, 2, 4, 10, "beam");
fixture!(keys, 1, 3, 6);
fixture!(laissez_vibrer_arpeggio, 1, 2, 12, "tied", "time");
fixture!(laissez_vibrer_tie_beam, 1, 2, 10, "beam", "tied", "time");
fixture!(laissez_vibrer_tie_head_direction, 1, 1, 2, "tied", "time");
fixture!(laissez_vibrer_ties, 1, 3, 28, "tied", "time");
fixture!(ledger_line_minimum, 1, 2, 12, "grace", "beam");
fixture!(ledger_line_shorten, 1, 5, 30, "beam");
fixture!(ledger_lines_dynamics, 1, 1, 5, "beam", "dynamics");
fixture!(ledger_lines_no_staff_lines, 1, 1, 2, warning = "layout");
fixture!(ledger_lines_non_merging, 1, 1, 4);
fixture!(ledger_lines_positioning, 1, 1, 4);
fixture!(ligature_bracket, 2, 4, 10);
fixture!(ligature_bracket_X_positions, 1, 4, 10);
fixture!(lyric_autoextender, 1, 8, 37, "lyric", "beam", "slur");
fixture!(
    lyric_autoextender_not_too_short,
    1,
    4,
    27,
    "lyric",
    "beam",
    "slur"
);
fixture!(
    lyric_autoextender_suppression_switch,
    1,
    2,
    16,
    "lyric",
    "beam",
    "slur"
);
fixture!(
    lyric_combine,
    3,
    6,
    62,
    "lyric",
    "grace",
    "beam",
    "tuplet",
    "slur"
);
fixture!(lyric_combine_in_sequential, 1, 1, 1, "lyric");
fixture!(lyric_combine_in_simultaneous, 1, 1, 1, "lyric");
fixture!(lyric_combine_new, 1, 2, 7, "lyric", "beam", "slur");
fixture!(lyric_combine_polyphonic, 1, 1, 12, "lyric");
fixture!(lyric_extender, 1, 2, 8, "lyric", "beam", "slur");
fixture!(lyric_extender_broken, 1, 5, 6, "lyric", "slur");
fixture!(lyric_extender_completion, 1, 3, 3, "lyric", "slur");
fixture!(lyric_extender_no_heads, 1, 2, 5, "lyric", "grace", "tied");
fixture!(lyric_extender_rest, 1, 6, 15, "lyric");
fixture!(lyric_extender_right_margin, 1, 2, 8, "lyric", "tied");
fixture!(lyric_hyphen, 1, 1, 4, "lyric", "slur");
fixture!(lyric_hyphen_break, 1, 5, 20, "lyric", "beam");
fixture!(lyric_hyphen_retain, 1, 2, 20, "lyric", "beam");
fixture!(lyric_hyphen_whiteout_color, 1, 4, 4, "lyric");
fixture!(
    lyric_ignore_melisma_alignment,
    1,
    1,
    4,
    "lyric",
    "beam",
    "slur"
);
fixture!(lyric_melisma_alignment, 1, 2, 8, "lyric", "slur");
fixture!(lyric_melisma_manual, 1, 2, 8, "lyric", "slur");
fixture!(lyric_melisma_melisma, 1, 1, 7, "lyric", "beam");
fixture!(lyric_phrasing, 1, 1, 10, "lyric", "beam", "slur");
fixture!(lyrics_after_grace, 1, 1, 3, "lyric", "grace", "slur");
fixture!(
    lyrics_aligned_above_stay_close_to_staff,
    2,
    8,
    32,
    "lyric",
    "slur"
);
fixture!(lyrics_bar, 2, 6, 6, "lyric");
fixture!(lyrics_melisma_beam, 1, 1, 6, "lyric", "beam");
fixture!(lyrics_pass_under_bar, 1, 2, 4, "lyric");
fixture!(lyrics_tenor_clef, 1, 1, 4, "lyric");
