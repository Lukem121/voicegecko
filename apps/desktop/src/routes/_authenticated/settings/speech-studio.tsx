import { Button } from '@acme/ui/components/ui/button';
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@acme/ui/components/ui/card';
import { Checkbox } from '@acme/ui/components/ui/checkbox';
import { Input } from '@acme/ui/components/ui/input';
import { Label } from '@acme/ui/components/ui/label';
import { Textarea } from '@acme/ui/components/ui/textarea';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Ear, FileAudio, Languages, LoaderCircle, Mic, Square } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { useAddDictionary } from '~/features/dictionary/use-add-dictionary';
import {
  LanguageField,
  speechSelectClass,
  StyleField,
} from '~/features/speech/speech-fields';
import { type RecordingOptions, recordingService } from '~/services/recording.service';
import {
  analyzeSpeech,
  getSpeechTools,
  saveSpeechExport,
  speechToolsKey,
  type SpeechRequest,
  type SpeechResult,
  type SpeechStyle,
} from '~/services/speech-tools.service';
import { useDictationStore } from '~/stores/dictation.store';
import { useEventStore } from '~/stores/event.store';

export const Route = createFileRoute('/_authenticated/settings/speech-studio')({
  component: SpeechStudio,
});

const RECORDING: RecordingOptions = {
  outputTarget: 'score_only',
  mode: 'toggle_batch',
  playStartSound: false,
  playEndSound: false,
};
const SETUP_URL =
  'https://github.com/Lukem121/voicegecko/tree/main/apps/desktop/benchmarks';
const WORDS_PER_PAGE = 80;

function displayTime(seconds: number) {
  const centiseconds = Math.round(seconds * 100);
  const minutes = Math.floor(centiseconds / 6000);
  return `${minutes}:${((centiseconds % 6000) / 100).toFixed(2).padStart(5, '0')}`;
}

function speakerName(speaker: string) {
  const slot = /^spk:(\d+)$/.exec(speaker);
  return slot ? `Speaker ${Number(slot[1]) + 1}` : speaker;
}

function SpeechStudio() {
  const queryClient = useQueryClient();
  const { data: tools, isError } = useQuery({
    queryKey: speechToolsKey,
    queryFn: getSpeechTools,
  });
  const recordingStatus = useEventStore((state) => state.recordingStatus);
  const sessionTarget = useDictationStore((state) => state.outputTarget);
  const liveDraft = useDictationStore((state) => state.partialText);
  const liveError = useDictationStore((state) => state.livePreviewError);
  const capturing = useRef(false);
  const [recordingHere, setRecordingHere] = useState(false);
  const [task, setTask] = useState<SpeechRequest['task']>('transcribe');
  const [model, setModel] = useState('');
  const [language, setLanguage] = useState('auto');
  const [target, setTarget] = useState('en');
  const [style, setStyle] = useState<SpeechStyle>('standard');
  const [dictionary, setDictionary] = useState(false);
  const [hints, setHints] = useState('');
  const [instructions, setInstructions] = useState('');
  const [timestamps, setTimestamps] = useState(false);
  const [speakers, setSpeakers] = useState(false);
  const [question, setQuestion] = useState('');
  const [result, setResult] = useState<SpeechResult | null>(null);
  const [resultTask, setResultTask] = useState<SpeechRequest['task']>('transcribe');
  const [editedText, setEditedText] = useState('');
  const [spelling, setSpelling] = useState('');
  const { addWord, isAdding } = useAddDictionary();
  const [wordPage, setWordPage] = useState(0);

  const readyModels = tools?.models.filter((candidate) => candidate.ready) ?? [];
  const selectedModel =
    readyModels.find((candidate) => candidate.id === model)?.id ??
    readyModels.find((candidate) => candidate.id === 'nemotron-nvfp4')?.id ??
    readyModels[0]?.id;

  const analysis = useMutation({
    mutationFn: analyzeSpeech,
    onSuccess: (output, request) => {
      if (!output) return;
      setResult(output);
      setResultTask(request.task);
      setEditedText(
        output.text.replace(
          /<spk:(\d+)>/g,
          (_, index: string) => `${speakerName(`spk:${index}`)}:`
        )
      );
      setWordPage(0);
      setSpelling('');
    },
    onError: (error) => toast.error(String(error)),
  });

  const recording = useMutation({
    mutationFn: async () => {
      if (recordingHere) {
        try {
          await recordingService.toggleRecording(RECORDING);
        } finally {
          if (useEventStore.getState().recordingStatus !== 'recording') {
            capturing.current = false;
            setRecordingHere(false);
            void queryClient.invalidateQueries({ queryKey: speechToolsKey });
          }
        }
        return;
      }
      capturing.current = true;
      try {
        await recordingService.toggleRecording({
          ...RECORDING,
          showLivePreview: tools?.liveReady,
        });
      } finally {
        capturing.current = useEventStore.getState().recordingStatus === 'recording';
        setRecordingHere(capturing.current);
      }
    },
    onError: (error) => toast.error(String(error)),
  });

  const save = useMutation({
    mutationFn: ({
      format,
      contents,
    }: {
      format: 'text' | 'json' | 'vtt';
      contents: string;
    }) => saveSpeechExport(format, contents),
    onSuccess: (saved) => {
      if (saved) toast.success('Export saved');
    },
    onError: (error) => toast.error(String(error)),
  });

  useEffect(
    () => () => {
      if (capturing.current)
        void recordingService.cancelRecording().catch(() => undefined);
    },
    []
  );

  useEffect(() => {
    if (recordingHere && recordingStatus === 'idle') {
      capturing.current = false;
      setRecordingHere(false);
      void queryClient.invalidateQueries({ queryKey: speechToolsKey });
    }
  }, [queryClient, recordingHere, recordingStatus]);

  const run = (source: SpeechRequest['source']) => {
    if (!selectedModel) return;
    const base = { source, model: selectedModel, language, style, dictionary, hints };
    switch (task) {
      case 'translate':
        analysis.mutate({ ...base, task, target });
        break;
      case 'ask':
        analysis.mutate({ ...base, task, question });
        break;
      case 'transcribe':
        analysis.mutate({ ...base, task, timestamps, speakers, instructions });
        break;
    }
  };

  const saveSpelling = async () => {
    try {
      await addWord({ word: spelling.trim() });
      setSpelling('');
      toast.success('Spelling saved to your dictionary');
    } catch (error) {
      toast.error(String(error));
    }
  };

  const busy =
    analysis.isPending || recording.isPending || recordingStatus === 'processing';
  const isRecording =
    recordingHere && recordingStatus === 'recording' && sessionTarget === 'score_only';
  const canAnalyze =
    Boolean(selectedModel) &&
    !busy &&
    recordingStatus === 'idle' &&
    (task !== 'ask' || Boolean(question.trim()));
  const canRecord = !busy && (isRecording || recordingStatus === 'idle');
  const firstWord = wordPage * WORDS_PER_PAGE;

  return (
    <div className="mx-auto max-w-4xl space-y-5 p-6">
      <header className="space-y-1">
        <h1 className="font-semibold text-2xl">Speech Studio</h1>
        <p className="text-muted-foreground text-sm">
          Work with an audio file or record a take. Processing stays on this device.
        </p>
      </header>

      <Card>
        <CardHeader>
          <CardTitle>Audio</CardTitle>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="flex flex-wrap items-center gap-2">
            <Button
              disabled={!canRecord}
              onClick={() => recording.mutate()}
              type="button"
              variant={isRecording ? 'destructive' : 'outline'}
            >
              {isRecording ? <Square className="size-4" /> : <Mic className="size-4" />}
              {isRecording ? 'Stop recording' : 'Record audio'}
            </Button>
            <Button disabled={!canAnalyze} onClick={() => run('file')} type="button">
              <FileAudio className="size-4" /> Open audio file
            </Button>
            <Button
              disabled={!canAnalyze || !tools?.hasRecording}
              onClick={() => run('last_recording')}
              type="button"
              variant="secondary"
            >
              Run on last recording
            </Button>
          </div>
          {isRecording && tools?.liveReady ? (
            <div className="rounded-md border bg-muted/40 p-3 text-sm">
              <p className="mb-1 font-medium">Live preview</p>
              <p>{liveError ?? (liveDraft || 'Listening for speech…')}</p>
            </div>
          ) : null}
          {isRecording ? null : (
            <p className="text-muted-foreground text-xs">
              Open a WAV, FLAC or MP3, or use your last recording. Studio recordings stay
              here for review.
            </p>
          )}
          {analysis.isPending ? (
            <p
              className="flex items-center gap-2 text-muted-foreground text-sm"
              role="status"
            >
              <LoaderCircle className="size-4 animate-spin" /> Processing audio locally…
            </p>
          ) : null}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Task and options</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          {isError ? (
            <p className="text-destructive text-sm" role="alert">
              Could not read the installed speech models.
            </p>
          ) : null}
          {tools && !selectedModel ? (
            <p className="text-muted-foreground text-sm">
              Install either Nemotron decoder to use these tools.{' '}
              <a className="underline" href={SETUP_URL} target="_blank" rel="noreferrer">
                Model setup
              </a>
            </p>
          ) : null}
          <fieldset className="space-y-4" disabled={busy || isRecording || !tools}>
            <div aria-label="Speech task" className="flex flex-wrap gap-2" role="group">
              <Button
                aria-pressed={task === 'transcribe'}
                onClick={() => setTask('transcribe')}
                type="button"
                variant={task === 'transcribe' ? 'secondary' : 'outline'}
              >
                Transcribe
              </Button>
              <Button
                aria-pressed={task === 'translate'}
                onClick={() => setTask('translate')}
                type="button"
                variant={task === 'translate' ? 'secondary' : 'outline'}
              >
                <Languages className="size-4" /> Translate
              </Button>
              <Button
                aria-pressed={task === 'ask'}
                onClick={() => setTask('ask')}
                type="button"
                variant={task === 'ask' ? 'secondary' : 'outline'}
              >
                <Ear className="size-4" /> Ask about audio
              </Button>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="studio-decoder">Model</Label>
                <select
                  className={speechSelectClass}
                  disabled={readyModels.length === 0}
                  id="studio-decoder"
                  onChange={(event) => setModel(event.target.value)}
                  value={selectedModel ?? ''}
                >
                  {readyModels.length === 0 ? (
                    <option value="">No Nemotron model installed</option>
                  ) : null}
                  {readyModels.map((candidate) => (
                    <option key={candidate.id} value={candidate.id}>
                      {candidate.name}
                    </option>
                  ))}
                </select>
              </div>
              <LanguageField
                auto
                id="studio-spoken-language"
                label="Spoken language"
                languages={tools?.languages ?? []}
                onChange={setLanguage}
                value={language}
              />
              {task === 'translate' ? (
                <LanguageField
                  id="studio-translation-language"
                  label="Translate to"
                  languages={tools?.languages ?? []}
                  onChange={setTarget}
                  value={target}
                />
              ) : null}
              {task === 'transcribe' ? (
                <StyleField id="studio-text-style" onChange={setStyle} value={style} />
              ) : null}
            </div>

            {task === 'transcribe' ? (
              <>
                <div className="flex flex-wrap gap-x-5 gap-y-2">
                  <Label className="flex items-center gap-2">
                    <Checkbox
                      checked={timestamps || speakers}
                      disabled={speakers}
                      onCheckedChange={(checked) => setTimestamps(checked === true)}
                    />
                    Word timings and subtitles
                  </Label>
                  <Label className="flex items-center gap-2">
                    <Checkbox
                      checked={speakers}
                      onCheckedChange={(checked) => setSpeakers(checked === true)}
                    />
                    Speaker labels
                  </Label>
                  <Label className="flex items-center gap-2">
                    <Checkbox
                      checked={dictionary}
                      onCheckedChange={(checked) => setDictionary(checked === true)}
                    />
                    Use my dictionary
                  </Label>
                </div>
                <div className="grid gap-3 sm:grid-cols-2">
                  <div className="space-y-2">
                    <Label htmlFor="studio-context">Spellings for this recording</Label>
                    <Textarea
                      id="studio-context"
                      maxLength={900}
                      onChange={(event) => setHints(event.target.value)}
                      placeholder="Names or terms, separated by commas or new lines"
                      rows={2}
                      value={hints}
                    />
                  </div>
                  <div className="space-y-2">
                    <Label htmlFor="studio-instructions">Custom formatting</Label>
                    <Textarea
                      id="studio-instructions"
                      maxLength={500}
                      onChange={(event) => setInstructions(event.target.value)}
                      placeholder="For example, write measurements with their units"
                      rows={2}
                      value={instructions}
                    />
                  </div>
                </div>
              </>
            ) : null}
            {task === 'ask' ? (
              <div className="space-y-2">
                <Label htmlFor="studio-question">Question</Label>
                <Textarea
                  id="studio-question"
                  maxLength={500}
                  onChange={(event) => setQuestion(event.target.value)}
                  placeholder="For example, what action did the speaker agree to take?"
                  value={question}
                />
              </div>
            ) : null}
          </fieldset>
        </CardContent>
      </Card>

      {result ? (
        <Card>
          <CardHeader>
            <CardTitle>
              {resultTask === 'transcribe'
                ? 'Transcript'
                : resultTask === 'translate'
                  ? 'Translation'
                  : 'Answer'}
            </CardTitle>
            <CardDescription>
              {result.source}
              {result.alignment === 'unavailable'
                ? ' · Word timings unavailable for this recording'
                : ''}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <Textarea
              aria-label="Editable result"
              className="min-h-36"
              onChange={(event) => setEditedText(event.target.value)}
              onSelect={(event) => {
                const field = event.currentTarget;
                const selection = field.value
                  .slice(field.selectionStart, field.selectionEnd)
                  .trim();
                if (selection && selection.length <= 80 && !/[\r\n]/.test(selection))
                  setSpelling(selection);
              }}
              value={editedText}
            />
            {!result.text ? (
              <p className="text-muted-foreground text-sm" role="status">
                No speech found in the recording.
              </p>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button
                disabled={!editedText.trim()}
                onClick={() =>
                  void writeText(editedText).then(
                    () => toast.success('Copied'),
                    (error) => toast.error(String(error))
                  )
                }
                size="sm"
                type="button"
                variant="outline"
              >
                Copy text
              </Button>
              <Button
                disabled={!editedText.trim() || save.isPending}
                onClick={() => save.mutate({ format: 'text', contents: editedText })}
                size="sm"
                type="button"
                variant="outline"
              >
                Save text
              </Button>
              <Button
                disabled={save.isPending}
                onClick={() =>
                  save.mutate({
                    format: 'json',
                    contents: JSON.stringify(result, null, 2),
                  })
                }
                size="sm"
                type="button"
                variant="outline"
              >
                Save original JSON
              </Button>
              {result.vtt ? (
                <Button
                  disabled={save.isPending}
                  onClick={() =>
                    save.mutate({ format: 'vtt', contents: result.vtt ?? '' })
                  }
                  size="sm"
                  type="button"
                  variant="outline"
                >
                  Save subtitles (.vtt)
                </Button>
              ) : null}
            </div>
            {resultTask === 'transcribe' ? (
              <div className="space-y-2">
                <Label htmlFor="studio-save-spelling">Remember a spelling</Label>
                <div className="flex flex-wrap gap-2">
                  <Input
                    className="flex-1"
                    id="studio-save-spelling"
                    maxLength={80}
                    onChange={(event) => setSpelling(event.target.value)}
                    placeholder="Select text above or enter the correct spelling"
                    value={spelling}
                  />
                  <Button
                    disabled={!spelling.trim() || isAdding}
                    onClick={() => void saveSpelling()}
                    type="button"
                    variant="secondary"
                  >
                    Add to dictionary
                  </Button>
                </div>
              </div>
            ) : null}
            {result.words.length > 0 ? (
              <details className="space-y-2 rounded-md border p-3">
                <summary className="cursor-pointer font-medium text-sm">
                  Word timings
                </summary>
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-sm">
                    <thead className="text-muted-foreground">
                      <tr>
                        <th>Word</th>
                        <th>Start</th>
                        <th>End</th>
                        <th>Speaker</th>
                      </tr>
                    </thead>
                    <tbody>
                      {result.words
                        .slice(firstWord, firstWord + WORDS_PER_PAGE)
                        .map((word) => (
                          <tr className="border-t tabular-nums" key={word.index}>
                            <td className="py-1">{word.word}</td>
                            <td>{displayTime(word.start)}</td>
                            <td>{displayTime(word.end)}</td>
                            <td>{word.speaker ? speakerName(word.speaker) : '—'}</td>
                          </tr>
                        ))}
                    </tbody>
                  </table>
                </div>
                {result.words.length > WORDS_PER_PAGE ? (
                  <div className="flex flex-wrap items-center gap-2">
                    <Button
                      disabled={wordPage === 0}
                      onClick={() => setWordPage(wordPage - 1)}
                      size="sm"
                      type="button"
                      variant="outline"
                    >
                      Previous
                    </Button>
                    <span className="text-muted-foreground text-xs">
                      {firstWord + 1}–
                      {Math.min(result.words.length, firstWord + WORDS_PER_PAGE)} of{' '}
                      {result.words.length}
                    </span>
                    <Button
                      disabled={firstWord + WORDS_PER_PAGE >= result.words.length}
                      onClick={() => setWordPage(wordPage + 1)}
                      size="sm"
                      type="button"
                      variant="outline"
                    >
                      Next
                    </Button>
                  </div>
                ) : null}
              </details>
            ) : null}
          </CardContent>
        </Card>
      ) : null}
    </div>
  );
}
