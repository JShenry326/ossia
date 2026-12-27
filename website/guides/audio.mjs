export default {
  slug: 'audio-to-sheet-music',
  example: 'transcribe-audio',
  setupStep: 2,
  setup: 'audio-transcription',
  zh: {
    title: '把音频转成乐谱',
    summary:
      '用一段 WAV 录音生成乐谱草稿。先听准重拍，再校对音高、节奏和声部，最后整理成适合练习的谱面。',
    prompt:
      '请用 Ossia 将这段 WAV 录音转成钢琴谱草稿。先检查是否有适合钢琴的音频转谱服务，再判断速度、拍号和第一拍的位置。保留原始转写结果供核对，标出不确定的时间段和对应小节。',
    caption: '从音频转写草稿中检查速度和谱面布局',
    steps: [
      [
        '截取一段容易核对的录音',
        '先准备一段包含完整乐句的 WAV，建议从十几秒的独奏开始。保留弱起和结尾余音，记下片段在原录音中的起点。把文件交给 Agent 时，说明你想得到完整总谱、钢琴谱还是某一件乐器的分谱。',
      ],
      [
        '选择适合录音的服务',
        '音频转谱是实验性功能。在“模型服务 → 音频转谱”中查看支持的乐器、许可和使用条件，再启用服务。只有服务能区分合奏中的乐器时，才能按识别出的乐器筛选分谱。若伴奏盖住了目标声部，可以先试听分离出的音轨。',
      ],
      [
        '找出第一拍',
        '一边听原录音一边打拍子，数出每组重拍之间有几拍。对照草稿中的小节线，检查开头是不是弱起。如果听起来速度差了一倍，先让 Agent 比较两种拍速下的连音和音符时值，再决定采用哪一种。',
      ],
      [
        '按乐句循环对听',
        '在乐谱中框选两到四小节，放慢速度循环播放，再听录音中的同一段。先听低音换和弦的时刻，再听旋律起音。钢琴踏板的余音可能被写得过长，密集和弦也可能漏音。按时间点记录差异。',
      ],
      [
        '整理草稿并保存',
        '先修正节拍和音符，再让 Agent 整理左右手、连梁和换行。请它列出省略的音符和仍有疑问的声部。保存可编辑版本后，按练习需要导出 PDF 或 MIDI。',
      ],
    ],
    issue: '为什么谱面上有很多很短的休止符？',
    fix: '演奏中的轻微提前、拖拍和断奏都可能留下细碎时值。先听这些空隙是否规律，再比较简化前后的播放。保留真正的切分和有意的停顿。',
    follow:
      '请对照录音 00:06 到 00:12，找出对应小节。检查低音换拍和右手短休止，先给我一个节奏更易读的版本，保留原有切分和弱起。',
  },
  en: {
    title: 'Transcribe an audio recording into sheet music',
    summary:
      'Start with a WAV recording and a draft score. Find the downbeat, check pitch and rhythm by ear, then lay out the parts for practice.',
    prompt:
      'Use Ossia to draft a piano score from this WAV recording. Check for a transcription service that supports piano. Estimate the tempo, meter and downbeat. Keep the raw transcription for comparison and flag uncertain timestamps with their measure numbers.',
    caption: 'Reviewing tempo and layout in a score transcribed from audio',
    steps: [
      [
        'Start with a short phrase',
        'Try a WAV clip with a complete solo phrase, about 15 seconds long. Keep any pickup and the final decay. Note where the clip starts in the original recording. Tell your agent whether you want a full score, a piano score or a single instrumental part.',
      ],
      [
        'Choose a suitable service',
        'Audio transcription is experimental. Under Model services → Audio transcription, check instrument support, licensing and usage terms before enabling a service. To extract an instrument from an ensemble, the service must distinguish the instruments. If the accompaniment masks your part, try listening to a separated track first.',
      ],
      [
        'Locate the downbeat',
        'Tap along to the original and count beats between strong accents. Compare those accents with the barlines and listen for a pickup. If the tempo seems doubled or halved, have the agent compare note values and tuplets at both speeds before settling on one.',
      ],
      [
        'Compare one phrase at a time',
        'Select two to four measures and loop them at a slower tempo. Listen to the same passage in the recording. Follow bass changes first and melody attacks second. Pedal resonance can produce overlong notes, and dense chords can lose notes. Mark the timestamps where you hear differences.',
      ],
      [
        'Prepare a readable score',
        'Correct the beat and notes first. Then ask the agent to organize the hands, beaming and system breaks. Ask which notes were omitted and which parts remain uncertain. Save an editable version and export PDF or MIDI for practice.',
      ],
    ],
    issue: 'Why are there so many tiny rests?',
    fix: 'A performer may play early, linger or release a note quickly. Listen for a pattern in the gaps and compare playback before and after simplifying. Preserve deliberate pauses and syncopation.',
    follow:
      'Find the measures that match 00:06 to 00:12 in the recording. Check the bass attacks and short rests in the right hand. Show me a more readable rhythm that keeps the syncopation and pickup.',
  },
};
