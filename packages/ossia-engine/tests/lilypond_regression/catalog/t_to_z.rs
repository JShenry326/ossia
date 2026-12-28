fixture!(tablature, 2, 4, 20, "fret", "string");
fixture!(tablature_banjo, 1, 3, 16, "fret", "string");
fixture!(
    tablature_chord_repetition_finger,
    2,
    2,
    32,
    "fret",
    "string",
    "beam",
    "tied",
    "fingering"
);
fixture!(tablature_default_strings, 2, 4, 24, "fret", "string");
fixture!(tablature_dot_placement, 2, 2, 18, "fret", "string");
fixture!(
    tablature_double_stem_tremolo,
    1,
    1,
    1,
    "fret",
    "string",
    "tremolo"
);
fixture!(tablature_glissando, 2, 6, 22, "glissando", "fret", "string");
fixture!(
    tablature_grace_notes,
    2,
    10,
    48,
    "fret",
    "string",
    "grace",
    "slur"
);
fixture!(tablature_harmonic, 1, 1, 8, "fret", "string");
fixture!(
    tablature_harmonic_functions,
    2,
    12,
    62,
    "fret",
    "string",
    "octave-shift",
    "beam",
    "slur",
    "tied"
);
fixture!(tablature_letter, 1, 4, 20, "fret", "string");
fixture!(tablature_new_line_spacer, 1, 2, 2, "fret", "string");
fixture!(tablature_open_string_chord, 1, 2, 4, "fret", "string");
fixture!(tablature_open_string_handling, 1, 2, 4, "fret", "string");
fixture!(tablature_slide, 1, 1, 4, "glissando", "fret", "string");
fixture!(
    tablature_slurs_with_beams,
    3,
    6,
    60,
    "fret",
    "string",
    "beam",
    "slur"
);
fixture!(tablature_string_tunings, 1, 1, 4, "fret", "string");
fixture!(tablature_tie_behaviour, 2, 42, 144, "beam", "tied", "time");
fixture!(tag_filter, 3, 9, 16, "fingering");
fixture!(tenuto_priority, 1, 1, 4);
fixture!(text_end_mark_break_visibility, 1, 3, 3, "repeat");
fixture!(text_mark, 1, 5, 10, "repeat");
fixture!(text_mark_break_visibility, 1, 3, 6);
fixture!(text_mark_marklengthon, 1, 1, 3);
fixture!(text_script_vertical_skylines, 1, 4, 8);
fixture!(text_spanner, 1, 4, 4, "wedge");
fixture!(text_spanner_attachment_alignment, 2, 2, 10, "beam");
fixture!(text_spanner_full_rest, 1, 7, 7);
fixture!(text_spanner_override_order, 1, 2, 8);
fixture!(tie_accidental, 1, 1, 3, "tied");
fixture!(tie_broken, 1, 2, 9, "tied");
fixture!(tie_broken_minimum_length, 1, 2, 6, "beam", "tied");
fixture!(tie_broken_other_staff, 2, 4, 4, "tied");
fixture!(tie_chord, 1, 44, 312, "tied");
fixture!(tie_chord_broken_extremal, 1, 3, 6, "tied");
fixture!(tie_dash, 1, 8, 16, "tied");
fixture!(tie_direction_broken, 1, 3, 4, "tied");
fixture!(tie_direction_manual, 1, 1, 5, "slur", "tied");
fixture!(tie_dot, 1, 1, 8, "beam", "tied");
fixture!(tie_manual, 1, 1, 8, "tied");
fixture!(tie_manual_vertical_tune, 1, 1, 3, "tied");
fixture!(tie_pitched_trill, 1, 2, 2, "tied");
fixture!(tie_semi_single, 1, 3, 9, "tied", "time");
fixture!(tie_single, 1, 9, 42, "beam", "tied");
fixture!(tie_single_chord, 1, 1, 5, "tied");
fixture!(tie_single_manual, 1, 2, 8, "tied");
fixture!(time_beat_structure_duple, 1, 3, 90, "beam", "tuplet");
fixture!(
    time_beat_structure_fractional,
    1,
    4,
    81,
    "tuplet",
    "beam",
    "time"
);
fixture!(time_beat_structure_triple, 1, 3, 90, "beam", "tuplet");
fixture!(time_denominator_breve, 2, 6, 16, "time");
fixture!(time_signature_c, 1, 5, 6, "tuplet", "time");
fixture!(time_signature_note_flag_style, 1, 3, 3);
fixture!(time_signature_note_position, 1, 4, 4);
fixture!(time_signature_numbered, 1, 7, 11, "tuplet", "time");
fixture!(time_signature_numeric_and_default, 2, 6, 6);
fixture!(time_signature_settings_measure_structure, 1, 1, 15, "beam");
fixture!(time_signature_single_number, 1, 6, 8, "tuplet", "time");
fixture!(time_submeasure_structure, 1, 3, 150, "beam", "tuplet");
fixture!(trill_spanner_accidental, 1, 2, 4);
fixture!(trill_spanner_broken, 1, 3, 3);
fixture!(trill_spanner_direction, 1, 1, 4);
fixture!(trill_spanner_no_outside_staff_priority, 1, 1, 4);
fixture!(trill_spanner_pitched, 1, 1, 2);
fixture!(trill_spanner_pitched_consecutive, 1, 3, 12, "tied");
fixture!(trill_spanner_pitched_forced, 1, 2, 8);
fixture!(trill_spanner_scaled, 2, 4, 4);
fixture!(trill_spanner_to_barline, 1, 2, 2);
fixture!(tuplet_bracket_X_positions, 1, 3, 16, "beam", "tuplet");
fixture!(
    tuplet_bracket_avoid_fingering,
    1,
    1,
    2,
    "tuplet",
    "fingering"
);
fixture!(
    tuplet_bracket_avoid_scripts,
    1,
    1,
    3,
    "tuplet",
    "soft-accent"
);
fixture!(tuplet_bracket_avoid_string_number, 1, 1, 2, "tuplet");
fixture!(tuplet_bracket_cross_staff, 1, 1, 12, "beam", "tuplet");
fixture!(tuplet_bracket_direction, 1, 5, 27, "tuplet");
fixture!(
    tuplet_bracket_outside_staff_priority,
    1,
    1,
    12,
    "tuplet",
    "soft-accent"
);
fixture!(tuplet_bracket_vertical_skylines, 1, 1, 4, "tuplet");
fixture!(tuplet_bracket_visibility, 1, 4, 40, "beam", "tuplet");
fixture!(
    tuplet_full_length,
    1,
    2,
    14,
    "beam",
    "tuplet",
    warning = "layout"
);
fixture!(tuplet_full_length_extent, 1, 3, 9, "beam", "tuplet");
fixture!(tuplet_gap, 1, 1, 4, "tuplet");
fixture!(tuplet_long_spanner, 1, 2, 25, "beam", "tuplet");
fixture!(tuplet_misplaced, 1, 1, 1, "tuplet");
fixture!(tuplet_no_stems, 1, 1, 3, "fret", "string", "tuplet");
fixture!(tuplet_number_french_kneed_beams, 1, 1, 22, "beam", "tuplet");
fixture!(
    tuplet_number_kneed_beam_even_stem_count,
    1,
    2,
    16,
    "beam",
    "tuplet"
);
fixture!(
    tuplet_number_kneed_beam_ledger_lines,
    1,
    2,
    21,
    "beam",
    "tuplet"
);
fixture!(
    tuplet_number_kneed_beam_positions,
    1,
    1,
    12,
    "beam",
    "tuplet"
);
fixture!(tuplet_number_outside_staff_positioning, 1, 1, 3, "tuplet");
fixture!(
    tuplet_number_outside_staff_priority,
    1,
    1,
    9,
    "beam",
    "tuplet"
);
fixture!(
    tuplet_number_shift_along_kneed_beam,
    1,
    1,
    12,
    "beam",
    "tuplet"
);
fixture!(tuplet_number_slur_script, 1, 2, 4, "beam", "tuplet", "slur");
fixture!(tuplet_number_staffline, 1, 2, 30, "beam", "tuplet");
fixture!(tuplet_number_staffline_size10, 1, 2, 30, "beam", "tuplet");
fixture!(tuplet_number_staffline_size40, 1, 2, 30, "beam", "tuplet");
fixture!(tuplet_numbers_kneed_beams, 1, 2, 18, "beam", "tuplet");
fixture!(
    tuplet_numbers_kneed_beams_accidentals,
    1,
    1,
    20,
    "beam",
    "tuplet"
);
fixture!(tuplet_properties, 1, 3, 34, "beam", "tuplet");
fixture!(tuplet_set, 1, 2, 2);
fixture!(tuplet_slope, 1, 6, 31, "tuplet");
fixture!(tuplet_slur_tweaks, 1, 1, 20, "beam", "tuplet");
fixture!(tuplet_slurs, 1, 2, 22, "beam", "tuplet");
fixture!(tuplet_staffline_collision, 1, 2, 12, "tuplet");
fixture!(tuplet_subdivision, 1, 1, 24, "beam", "tuplet");
fixture!(tuplet_text_different_numbers, 1, 3, 12, "tuplet");
fixture!(tuplet_text_fraction_with_notes, 1, 2, 8, "tuplet");
fixture!(tuplet_text_note_appended, 1, 1, 12, "beam", "tuplet");
fixture!(tuplets, 1, 3, 24, "beam", "tuplet");
fixture!(voice_follower, 1, 2, 3);
fixture!(voices_command, 1, 4, 8, "tied");
fixture!(volta_bracket_add_volta_hook, 1, 4, 4, "repeat", "ending");
fixture!(
    volta_bracket_vertical_skylines,
    1,
    8,
    24,
    "repeat",
    "ending"
);
fixture!(volta_broken_left_edge, 1, 25, 25, "repeat", "ending");
fixture!(volta_markup_text, 1, 3, 6);
fixture!(volta_multi_staff, 4, 12, 12, "repeat", "ending");
fixture!(volta_multi_staff_inner_staff, 4, 12, 12, "repeat", "ending");
fixture!(volta_number_offset, 1, 3, 3, "repeat", "ending");
fixture!(volta_spec_in_alternative, 1, 2, 6, "fingering");
fixture!(volta_spec_ossia, 2, 4, 2, "repeat", "ending");
fixture!(volta_spec_set, 1, 2, 2);
fixture!(volta_spec_unfold_in_unfold, 1, 3, 24, "fingering");
fixture!(volta_spec_unused, 1, 1, 4, "fingering");
fixture!(volta_spec_volta_in_unfold, 1, 6, 12, "repeat", "ending");
fixture!(vowel_transition, 1, 2, 8, "lyric", "beam", "slur");
fixture!(vowel_transition_broken, 1, 6, 7, "lyric", "slur");
fixture!(
    vowel_transition_delayed_start,
    1,
    3,
    7,
    "lyric",
    "beam",
    "slur",
    "tied"
);
fixture!(vowel_transition_minimum_length, 1, 10, 18, "lyric", "slur");
fixture!(
    vowel_transition_offset_syllable,
    1,
    3,
    7,
    "lyric",
    "slur",
    "tied"
);
fixture!(vowel_transition_padding, 1, 6, 12, "lyric", "slur");
fixture!(vowel_transition_padding_broken, 1, 8, 16, "lyric", "tied");
fixture!(vowel_transition_right_margin, 1, 3, 9, "lyric");
fixture!(zero_staff_space, 1, 1, 1);
