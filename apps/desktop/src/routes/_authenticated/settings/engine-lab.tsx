import { Input } from '@acme/ui/components/ui/input';
import { Label } from '@acme/ui/components/ui/label';
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Search } from 'lucide-react';
import { useState } from 'react';
import { formatLatency, whisperProfileLabel } from '~/lib/whisper-accuracy';
import { AccuracyTestCard } from '~/routes/_authenticated/settings/accuracy-test-card';
import { GpuWhisperModelsCard } from '~/routes/_authenticated/settings/gpu-whisper-models-card';
import { listWhisperModels } from '~/services/whisper-models.service';
import { useDictationStore } from '~/stores/dictation.store';

export const Route = createFileRoute('/_authenticated/settings/engine-lab')({
  component: EngineLabPage,
});

const refreshSpeechStatus = () => undefined;

function EngineLabPage() {
  const [modelSearch, setModelSearch] = useState('');
  const lastAccuracy = useDictationStore((s) => s.lastAccuracy);
  const { data: whisperModels = [] } = useQuery({
    queryKey: ['gpu-whisper-models'],
    queryFn: listWhisperModels,
  });
  const activeModel = whisperModels.find((model) => model.selected);
  let activeLabel = 'None selected';
  if (activeModel) {
    const profile = whisperProfileLabel(activeModel.id);
    activeLabel = profile === activeModel.id ? activeModel.name : profile;
  }

  return (
    <div className="mx-auto max-w-3xl space-y-6 p-6">
      <div>
        <h1 className="font-semibold text-2xl">Speed & accuracy</h1>
        <p className="text-muted-foreground text-sm">
          Record once, enter what you said, and compare installed models on the same audio.
        </p>
        <p className="mt-2 text-sm">
          <span className="text-muted-foreground">Using </span>
          <span className="font-medium">{activeLabel}</span>
          {lastAccuracy ? (
            <span className="text-muted-foreground">
              {' '}
              · last test {lastAccuracy.percent}% on {lastAccuracy.profileLabel}
              {lastAccuracy.latencyMs != null
                ? ` in ${formatLatency(lastAccuracy.latencyMs)}`
                : ''}
            </span>
          ) : null}
        </p>
      </div>

      <div className="space-y-2">
        <Label htmlFor="speech-model-search">Search speech models</Label>
        <div className="relative">
          <Search aria-hidden="true" className="absolute top-2.5 left-3 h-4 w-4 text-muted-foreground" />
          <Input
            className="pl-9"
            id="speech-model-search"
            onChange={(event) => setModelSearch(event.target.value)}
            placeholder="Try Nemotron, Qwen, or Whisper Turbo"
            type="search"
            value={modelSearch}
          />
        </div>
      </div>

      <AccuracyTestCard modelSearch={modelSearch} />
      <GpuWhisperModelsCard modelSearch={modelSearch} onRefreshStatus={refreshSpeechStatus} />
      <a
        className="text-sm underline"
        href="https://github.com/Lukem121/voicegecko/tree/main/apps/desktop/benchmarks"
        rel="noreferrer"
        target="_blank"
      >
        Windows CUDA model setup and corpus benchmarks
      </a>
    </div>
  );
}
