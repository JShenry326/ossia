fixture!(accidental_accent, 1, 1, 4, "beam");
fixture!(accidental_ancient, 1, 5, 15);
fixture!(accidental_broken_tie_spacing, 1, 3, 7, "tied");
fixture!(accidental_cautionary_script_placement, 1, 1, 4);
fixture!(accidental_clef_change, 1, 1, 6);
fixture!(accidental_collision, 1, 1, 2);
fixture!(accidental_fingering_collision, 1, 1, 4, "fingering");
fixture!(accidental_grouping, 1, 2, 10);
fixture!(accidental_piano, 1, 1, 6);
fixture!(accidental_placement, 1, 4, 44);
fixture!(accidental_placement_padding, 1, 2, 4);
fixture!(accidental_placement_samepitch, 1, 1, 12);
fixture!(accidental_suggestions, 1, 3, 9);
fixture!(accidental_unbroken_tie_spacing, 1, 4, 19, "tied");
fixture!(add_grace_property, 3, 3, 6, "grace");
fixture!(add_stem_support, 1, 6, 36, "beam", "fingering");
fixture!(allow_break, 1, 10, 40);
fixture!(alternative_mmrest, 1, 4, 4, "repeat", "ending");
fixture!(ambitus, 3, 3, 6);
fixture!(ambitus_ottava, 1, 1, 3, "octave-shift");
fixture!(ambitus_percussion_staves, 1, 1, 3, "unpitched");
fixture!(ambitus_pitch_ordering, 1, 1, 3);
fixture!(ambitus_skip_at_start, 1, 3, 4);
fixture!(ambitus_slur, 1, 1, 2, "slur");
fixture!(approximate_pitch, 1, 2, 10);
fixture!(approximate_pitch_chord_repeat, 1, 1, 4);
fixture!(approximate_pitch_head_direction_default, 1, 10, 67);
fixture!(approximate_pitch_head_direction_tweak, 1, 4, 12);
fixture!(approximate_pitch_tie, 1, 2, 4, "tied");
fixture!(approximate_pitch_var, 1, 1, 3);
fixture!(arpeggio_collision, 1, 1, 16, "arpeggiate");
fixture!(arpeggio_no_overshoot, 1, 6, 25, "arpeggiate");
fixture!(arpeggio_no_staff_symbol, 1, 1, 2, "arpeggiate");
fixture!(arpeggio_span_one_staff, 1, 1, 3, "arpeggiate");
fixture!(
    arpeggio_span_one_staff_collision,
    1,
    1,
    20,
    "arpeggiate",
    "beam"
);
fixture!(auto_beam, 1, 8, 14, "beam", "tied");
fixture!(auto_beam_beaming_override, 1, 2, 16, "beam");
fixture!(auto_beam_breathe, 1, 2, 16, "beam");
fixture!(auto_beam_exceptions, 1, 5, 114, "beam");
fixture!(auto_beam_no_beam, 1, 1, 4, "beam");
fixture!(auto_beam_ossia, 2, 2, 2);
fixture!(auto_beam_partial, 1, 1, 4, "beam");
fixture!(auto_beam_partial_grace, 1, 2, 11, "grace", "beam");
fixture!(auto_beam_recheck, 1, 3, 28, "beam");
fixture!(auto_beam_triplet, 1, 1, 10, "beam", "tuplet");
fixture!(auto_beam_tuplets, 1, 1, 12, "beam", "tuplet");
fixture!(
    auto_beam_without_bar_lines,
    1,
    5,
    16,
    "beam",
    "repeat",
    "ending"
);
fixture!(auto_breaks, 1, 63, 63);
fixture!(auto_change, 1, 2, 9);
fixture!(auto_line_breaks, 1, 35, 35);
fixture!(auto_page_breaks, 1, 60, 60);
fixture!(autobeam_3_4_rules, 1, 11, 56, "beam");
fixture!(autobeam_nobeam, 1, 1, 8, "beam");
fixture!(autobeam_tuplet_recheck, 1, 1, 8, "beam", "tuplet");
fixture!(autochange_after_rest, 1, 1, 4);
fixture!(autochange_keep_with_tag, 1, 1, 2);
fixture!(autochange_relative, 1, 3, 12);
fixture!(autochange_turning_pitch, 1, 2, 8);
fixture!(automatic_polyphony_context_id, 1, 1, 6);
fixture!(automatic_polyphony_drumstaff, 1, 3, 28, "unpitched", "beam");
fixture!(automatic_polyphony_tabstaff, 2, 6, 14, "fret", "string");
fixture!(
    bar_check_parallel_alternative_ok,
    2,
    6,
    6,
    "repeat",
    "ending"
);
fixture!(bar_check_redefine, 1, 1, 2);
fixture!(bar_line_define_bar_glyph, 2, 4, 10);
fixture!(bar_line_define_bar_glyph_empty, 1, 2, 8);
fixture!(bar_line_define_bar_line, 2, 6, 18);
fixture!(bar_line_define_bar_line_empty, 1, 2, 8);
fixture!(bar_line_define_measure, 1, 1, 2);
fixture!(bar_line_define_section, 1, 1, 2);
fixture!(bar_line_manual_v_repeat, 1, 2, 2, "repeat");
fixture!(bar_line_omit, 1, 2, 8);
fixture!(bar_line_right_justified, 5, 25, 20, "rehearsal");
fixture!(bar_line_section, 1, 2, 6);
fixture!(bar_line_staff_symbol_height_override, 1, 1, 1);
fixture!(bar_line_submeasure_bars_off, 1, 12, 30, "time");
fixture!(bar_line_submeasure_grace, 2, 4, 28, "grace", "beam", "time");
fixture!(bar_lines, 13, 117, 130);
fixture!(bar_number, 1, 6, 6);
fixture!(bar_number_break_alignment_list, 1, 6, 6);
fixture!(bar_number_no_bar_line, 1, 4, 8, warning = "layout");
fixture!(bar_number_nobreak, 1, 2, 2);
fixture!(bar_number_staff_group_context, 3, 12, 4);
fixture!(bar_number_volta_repeat_end, 1, 4, 4, "repeat", "ending");
fixture!(beam_auto, 1, 45, 581, "beam");
fixture!(beam_auto_knee, 1, 1, 12, "beam");
fixture!(beam_beamlet_break, 1, 2, 6, "beam");
fixture!(beam_beamlet_grace, 1, 2, 4, "grace", "beam");
fixture!(beam_beat_grouping, 1, 2, 6, "beam");
fixture!(beam_break, 1, 2, 4, "beam");
fixture!(beam_break_no_bar, 1, 2, 8, "beam");
fixture!(beam_center_slope, 1, 4, 32, "beam");
fixture!(beam_collision_accidentals, 1, 1, 6, "beam");
fixture!(beam_collision_basic, 1, 8, 111, "beam");
fixture!(beam_collision_beamcount, 1, 2, 32, "beam");
fixture!(beam_collision_classic, 1, 5, 37, "beam");
fixture!(beam_collision_cross_staff2, 1, 1, 9, "beam");
fixture!(beam_collision_feasible_region, 1, 2, 12, "beam");
fixture!(beam_collision_flag, 1, 1, 4, "beam");
fixture!(beam_collision_large_object, 1, 1, 6, "beam");
fixture!(beam_collision_off, 1, 2, 16, "grace", "beam");
fixture!(beam_collision_opposite_stem, 1, 4, 64, "beam");
fixture!(beam_collision_prefatory_matter, 1, 4, 12, "beam");
fixture!(beam_collision_scaled_staff, 1, 1, 4, "beam");
fixture!(beam_collision_voice_only, 1, 1, 10, "beam");
fixture!(beam_concave, 1, 22, 104, "beam");
fixture!(beam_concave_chord, 1, 4, 33, "beam", "tied");
fixture!(beam_concave_damped, 1, 5, 25, "beam");
fixture!(beam_cross_staff, 1, 4, 23, "beam");
fixture!(beam_cross_staff_auto_knee, 1, 1, 6, "beam");
fixture!(beam_cross_staff_rest, 1, 2, 6, "beam");
fixture!(beam_cross_staff_script, 1, 1, 4, "beam");
fixture!(beam_cross_staff_slope, 1, 3, 11, "beam", "slur", "tied");
fixture!(beam_damp, 1, 1, 16, "beam");
fixture!(beam_default_lengths, 1, 1, 11, "beam");
fixture!(beam_extreme, 1, 2, 24, "beam", "tuplet");
fixture!(beam_feather_knee_stem_length, 1, 1, 8, "beam");
fixture!(beam_flat_retain_direction, 1, 1, 5, "beam");
fixture!(beam_forced_direction, 1, 1, 4, "beam");
fixture!(beam_french, 1, 2, 36, "beam", "fingering");
fixture!(beam_funky, 1, 1, 16, "beam");
fixture!(beam_funky_beamlet, 1, 1, 9, "beam");
fixture!(beam_isknee, 1, 1, 3, "beam");
fixture!(beam_knee_advanced, 1, 22, 296, "beam");
fixture!(beam_knee_different_levels, 1, 2, 24, "beam");
fixture!(beam_knee_gould, 1, 10, 132, "beam");
fixture!(beam_knee_stemlet, 1, 1, 7, "beam");
fixture!(beam_knee_symmetry, 1, 1, 8, "beam");
fixture!(beam_length, 1, 1, 8, "beam");
fixture!(beam_manual_beaming, 1, 1, 6, "beam");
fixture!(beam_multiple_cross_staff, 1, 1, 15, "beam");
fixture!(beam_multiplicity_over_rests, 1, 2, 28, "beam", "tied");
fixture!(beam_outside_beamlets, 1, 1, 6, "beam");
fixture!(beam_over_barline, 1, 2, 5, "beam");
fixture!(beam_position, 1, 1, 10, "grace", "beam");
fixture!(beam_quant_standard, 1, 24, 96, "beam");
fixture!(beam_quanting_32nd, 1, 7, 60, "beam");
fixture!(beam_quanting_horizontal, 1, 3, 40, "beam");
fixture!(beam_quanting_overhang, 1, 2, 13, "beam");
fixture!(beam_rest, 1, 1, 12, "beam");
fixture!(beam_rest_extreme, 1, 1, 52, "beam");
fixture!(beam_second, 1, 1, 6, "beam");
fixture!(beam_shortened_lengths, 1, 1, 17, "beam");
fixture!(beam_single_stem, 1, 1, 2, "beam");
fixture!(beam_skip, 1, 1, 3, "beam");
fixture!(beam_slope_stemlet, 1, 1, 6, "beam", "tuplet");
fixture!(
    beam_standard_french_compare,
    2,
    2,
    54,
    "beam",
    "tuplet",
    "slur",
    "fingering"
);
fixture!(
    beam_subdivide_cancelling_tuplets,
    1,
    3,
    30,
    "beam",
    "tuplet"
);
fixture!(beam_subdivide_compound_meter, 1, 2, 42, "beam", "time");
fixture!(beam_subdivide_duplets, 1, 6, 80, "beam", "tuplet");
fixture!(beam_subdivide_grace, 1, 1, 18, "grace", "beam");
fixture!(beam_subdivide_incomplete_beam, 1, 8, 90, "beam");
fixture!(beam_subdivide_max_limit, 1, 1, 64, "beam");
fixture!(beam_subdivide_nested_triplets, 1, 3, 72, "beam", "tuplet");
fixture!(beam_subdivide_pentadecuplet, 1, 1, 15, "beam", "tuplet");
fixture!(beam_subdivide_quarter_notes, 1, 1, 16, "beam");
fixture!(beam_subdivide_trailing_stem, 1, 4, 23, "beam");
fixture!(beam_subdivide_triplet_variants, 1, 4, 96, "beam", "tuplet");
fixture!(beam_subdivide_tuplet_boundaries, 1, 1, 23, "beam", "tuplet");
fixture!(
    beam_subdivide_tuplet_grace,
    1,
    2,
    54,
    "grace",
    "beam",
    "tuplet"
);
fixture!(beam_subdivide_tuplets, 1, 1, 24, "beam", "tuplet");
fixture!(beam_subdivision, 1, 2, 80, "beam", warning = "layout");
fixture!(beam_unconnected_beamlets, 1, 1, 2, "beam");
fixture!(beaming, 1, 5, 45, "beam", "tuplet");
fixture!(beaming_ternary_metrum, 1, 1, 8, "beam");
fixture!(beaming_tuplet_regular, 1, 1, 16, "beam", "tuplet");
fixture!(beamlet_point_toward_beat, 1, 1, 8, "beam");
fixture!(beamlet_test, 1, 6, 54, "beam", "tuplet");
fixture!(beams, 1, 2, 12, "beam");
fixture!(beat_performer, 2, 10, 190, "unpitched", "beam");
fixture!(bend_after, 1, 5, 18);
fixture!(bend_after_start_in_grace, 2, 4, 12, "grace");
fixture!(bend_dot, 1, 2, 2);
fixture!(
    bend_spanner_consecutive,
    2,
    28,
    70,
    "fret",
    "string",
    "grace"
);
fixture!(bend_spanner_exclude_notes, 2, 16, 146, "fret", "string");
fixture!(bend_spanner_line_break, 2, 4, 4, "fret", "string");
fixture!(bend_spanner_staff_size, 4, 4, 8, "fret", "string");
fixture!(bend_spanner_styles, 2, 26, 42, "fret", "string", "grace");
fixture!(
    bend_spanner_tied_notes,
    2,
    16,
    44,
    "fret",
    "string",
    "grace",
    "tied"
);
fixture!(break_alignment_anchor_alignment, 1, 3, 3, "rehearsal");
fixture!(break_alignment_anchors, 1, 3, 3, "rehearsal");
fixture!(break_alignment_dynamics_over_staff, 1, 2, 2);
fixture!(break_no_bar_key, 1, 1, 2, warning = "layout");
fixture!(breath_mark_type, 1, 2, 8);
fixture!(breathing_sign, 1, 6, 24);
fixture!(breathing_sign_custom_staff, 1, 1, 2);
fixture!(breathing_sign_tight_spacing, 1, 1, 1);
fixture!(caesura_alignment_multiple, 3, 3, 3);
fixture!(caesura_articulation_multiple, 1, 2, 4);
fixture!(caesura_over_span_bar_line, 6, 24, 32);
fixture!(caesura_over_span_bar_line_sorting, 1, 1, 2);
fixture!(caesura_script_multiple, 1, 2, 4);
fixture!(choirstaff_dynamics_spacing, 2, 2, 8, "dynamics");
fixture!(
    chord_X_align_on_main_noteheads,
    1,
    4,
    34,
    "slur",
    "tied",
    "wedge",
    "dynamics"
);
fixture!(chord_changes, 1, 10, 30, "harmony");
fixture!(
    chord_changes_alternative,
    1,
    4,
    15,
    "harmony",
    "repeat",
    "ending"
);
fixture!(chord_dots, 1, 1, 25);
fixture!(chord_name_11_entry, 1, 1, 20);
fixture!(chord_name_entry, 1, 28, 105);
fixture!(chord_name_exceptions, 1, 2, 18, "harmony");
fixture!(chord_names_bass, 1, 2, 28, "harmony");
fixture!(chord_names_in_grand_staff, 1, 1, 8, "harmony");
fixture!(chord_names_rests, 1, 3, 2, "harmony");
fixture!(chord_names_spanbar, 2, 4, 17, "harmony", "beam", "tied");
fixture!(chord_repetition_script_stack, 1, 1, 6, "fingering");
fixture!(chord_scripts, 1, 2, 12);
fixture!(chord_tremolo_single, 1, 3, 6, "tremolo");
fixture!(chord_voicings, 1, 16, 144, "harmony");
fixture!(chordnames_nochord, 1, 12, 24, "harmony", "fret", "string");
fixture!(chords_funky_ignatzek, 1, 15, 79, "harmony");
fixture!(clef_change_at_end, 1, 1, 1);
fixture!(clef_force, 1, 1, 1);
fixture!(clef_transposition_optional, 1, 3, 3);
fixture!(clef_transposition_visibility, 1, 6, 12);
fixture!(clef_unchanged, 1, 3, 3);
fixture!(cluster, 2, 6, 14, "beam");
fixture!(cluster_break, 2, 4, 8);
fixture!(cluster_style, 1, 8, 3);
fixture!(collision_dots, 1, 2, 16, "beam");
fixture!(collision_dots_invert, 1, 1, 12);
fixture!(collision_dots_move, 1, 2, 32, "beam");
fixture!(collision_dots_up_space_dotted, 1, 1, 9);
fixture!(collision_harmonic_no_dots, 1, 1, 3);
fixture!(collision_head_chords, 1, 2, 17, "beam");
fixture!(collision_head_solfa_fa, 1, 2, 8);
fixture!(collision_heads, 1, 1, 6);
fixture!(collision_manual, 1, 1, 12);
fixture!(collision_merge_differently_dotted, 1, 2, 24, "beam");
fixture!(collision_merge_differently_headed, 1, 2, 8);
fixture!(collision_merge_dots, 1, 1, 4, "beam");
fixture!(collision_mesh, 1, 2, 26, "tied");
fixture!(collision_seconds, 1, 5, 61);
fixture!(collision_single_head, 1, 2, 13);
fixture!(collision_whole, 1, 8, 16);
fixture!(collisions, 1, 15, 101);
fixture!(completion_rest, 1, 17, 18);
fixture!(compound_time_signatures, 1, 16, 225, "beam", "time");
fixture!(context_nested_staffgroup, 4, 4, 4);
fixture!(context_string_tuning, 2, 4, 16, "fret", "string");
fixture!(cross_staff_stems, 1, 2, 23, "beam", "tuplet", "wedge");
