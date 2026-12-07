import { Button } from '@acme/ui/components/ui/button';
import { Input } from '@acme/ui/components/ui/input';
import { Label } from '@acme/ui/components/ui/label';
import { invoke } from '@tauri-apps/api/core';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { createFileRoute, Link } from '@tanstack/react-router';
import { Search } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { DictationOptions } from '~/features/speech/dictation-options';
import { formatLatency, whisperProfileLabel } from '~/lib/whisper-accuracy';
import { AccuracyTestCard } from '~/routes/_authenticated/settings/accuracy-test-card';
import { GpuWhisperModelsCard } from '~/routes/_authenticated/settings/gpu-whisper-models-card';
import { listComparisonModels, listWhisperModels } from '~/services/whisper-models.service';
import { useDictationStore } from '~/stores/dictation.store';
import type { EngineId } from '~/types/dictation-events';

export const Route = createFileRoute('/_authenticated/settings/engine-lab')({
  component: EngineLabPage,
});

const refreshSpeechStatus = () => undefined;

function EngineLabPage() {
  const queryClient = useQueryClient();
  const [modelSearch, setModelSearch] = useState('');
  const lastAccuracy = useDictationStore((s) => s.lastAccuracy);
  const { data: whisperModels = [] } = useQuery({
    queryKey: ['gpu-whisper-models'],
    queryFn: listWhisperModels,
  });
  const { data: engine } = useQuery({
    queryKey: ['dictation-engine'],
    queryFn: () => invoke<EngineId>('get_dictation_engine'),
  });
  const { data: comparisonModels = [] } = useQuery({
    queryKey: ['local-comparison-models'],
    queryFn: listComparisonModels,
  });
  const nemotron = comparisonModels.find((model) => model.id === 'nemotron-nvfp4');
  const usingNemotron = engine === 'nemotron_nvfp4';
  const { data: acceleration } = useQuery({
    queryKey: ['nemotron-acceleration'],
    queryFn: () => invoke<boolean | null>('get_nemotron_acceleration'),
    enabled: usingNemotron,
    refetchInterval: 3000,
  });
  const retryAcceleration = useMutation({
    mutationFn: () => invoke<boolean>('retry_nemotron_acceleration'),
    onSuccess: (accelerated) => {
      queryClient.setQueryData(['nemotron-acceleration'], accelerated);
      if (accelerated) {
        toast.success('DFlash acceleration is active');
      } else {
        toast.info('Nemotron is ready with standard decoding');
      }
    },
    onError: (error) => toast.error(String(error)),
  });
  const switchEngine = useMutation({
    mutationFn: (engine: EngineId) => invoke<EngineId>('set_dictation_engine', { engine }),
    onSuccess: (engine) => {
      queryClient.setQueryData(['dictation-engine'], engine);
      toast.success(engine === 'nemotron_nvfp4' ? 'Nemotron is ready for dictation' : 'Now using Whisper for dictation');
    },
    onError: (error) => toast.error(String(error)),
  });
  const activeModel = whisperModels.find((model) => model.selected);
  const accelerationLabel = acceleration ? 'DFlash acceleration active' : 'Standard decoding active';
  let activeLabel = 'None selected';
  if (usingNemotron) {
    activeLabel = 'Nemotron 3.5 Transcribe · NVFP4';
  } else if (activeModel) {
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
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border p-4">
        <div>
          <h2 className="font-medium text-sm">Everyday dictation</h2>
          <p className="text-muted-foreground text-sm" role="status">
            {switchEngine.isPending && !usingNemotron ? 'Loading Nemotron into GPU memory…' : activeLabel}
          </p>
          {usingNemotron && nemotron?.ready === false ? (
            <p className="text-destructive text-sm">Nemotron setup required.</p>
          ) : null}
          {usingNemotron && (retryAcceleration.isPending || typeof acceleration === 'boolean') ? (
            <p className="text-muted-foreground text-xs" role="status">
              {retryAcceleration.isPending ? 'Reloading Nemotron…' : accelerationLabel}
            </p>
          ) : null}
        </div>
        <div className="flex flex-wrap gap-2">
          {usingNemotron && (acceleration === false || retryAcceleration.isPending) ? (
            <Button
              disabled={switchEngine.isPending || retryAcceleration.isPending}
              onClick={() => retryAcceleration.mutate()}
              type="button"
              variant="outline"
            >
              Retry acceleration
            </Button>
          ) : null}
          {usingNemotron || nemotron?.ready ? (
            <Button
              disabled={!engine || switchEngine.isPending || retryAcceleration.isPending}
              onClick={() => switchEngine.mutate(usingNemotron ? 'insanely_fast_whisper' : 'nemotron_nvfp4')}
              type="button"
              variant={usingNemotron ? 'outline' : 'default'}
            >
              {usingNemotron ? 'Switch to Whisper' : 'Use Nemotron NVFP4 for dictation'}
            </Button>
          ) : null}
        </div>
      </div>

      <DictationOptions />
      <Link className="inline-flex text-sm underline" to="/settings/speech-studio">
        Open Speech Studio
      </Link>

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

      {lastAccuracy ? (
        <p className="text-muted-foreground text-sm">
          Last test {lastAccuracy.percent}% on {lastAccuracy.profileLabel}
          {lastAccuracy.latencyMs != null ? ` in ${formatLatency(lastAccuracy.latencyMs)}` : ''}
        </p>
      ) : null}
      <AccuracyTestCard modelSearch={modelSearch} usingNemotron={usingNemotron} />
      <GpuWhisperModelsCard
        modelSearch={modelSearch}
        onRefreshStatus={refreshSpeechStatus}
        onUseWhisper={() => switchEngine.mutate('insanely_fast_whisper')}
        usingNemotron={usingNemotron}
      />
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
