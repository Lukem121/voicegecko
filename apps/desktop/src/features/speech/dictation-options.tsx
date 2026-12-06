import { Button } from '@acme/ui/components/ui/button';
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@acme/ui/components/ui/collapsible';
import { Label } from '@acme/ui/components/ui/label';
import { Switch } from '@acme/ui/components/ui/switch';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { ChevronDown } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { LanguageField, StyleField } from '~/features/speech/speech-fields';
import {
  downloadLivePreviewModel,
  getSpeechTools,
  saveSpeechPreferences,
  speechToolsKey,
  type SpeechPreferences,
  type SpeechTools,
} from '~/services/speech-tools.service';

export function DictationOptions() {
  const [draft, setDraft] = useState<SpeechPreferences | null>(null);
  const queryClient = useQueryClient();
  const { data } = useQuery({ queryKey: speechToolsKey, queryFn: getSpeechTools });
  const save = useMutation({
    mutationFn: saveSpeechPreferences,
    onSuccess: (preferences) => {
      queryClient.setQueryData<SpeechTools>(speechToolsKey, (current) =>
        current ? { ...current, preferences } : current
      );
      setDraft(null);
      toast.success('Dictation options saved');
    },
    onError: (error) => toast.error(String(error)),
  });
  const download = useMutation({
    mutationFn: downloadLivePreviewModel,
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: speechToolsKey });
      toast.success('The live preview model is ready');
    },
    onError: (error) => toast.error(String(error)),
  });
  const options = draft ?? data?.preferences;
  if (!options || !data) return null;

  return (
    <Collapsible className="rounded-xl border px-4">
      <CollapsibleTrigger className="group flex min-h-11 w-full items-center justify-between gap-2 text-left font-medium text-sm">
        Dictation options
        <ChevronDown
          aria-hidden="true"
          className="size-4 text-muted-foreground group-data-[state=open]:rotate-180"
        />
      </CollapsibleTrigger>
      <CollapsibleContent className="space-y-4 pb-4">
        <fieldset className="space-y-4" disabled={save.isPending}>
          <div className="grid gap-4 sm:grid-cols-2">
            <LanguageField
              auto
              id="dictation-spoken-language"
              label="Spoken language"
              languages={data.languages}
              onChange={(language) => setDraft({ ...options, language })}
              value={options.language}
            />
            <StyleField
              id="dictation-speech-style"
              onChange={(style) => setDraft({ ...options, style })}
              value={options.style}
            />
          </div>
          <div className="flex items-center gap-3">
            <Switch
              checked={options.useDictionary}
              id="dictation-dictionary"
              onCheckedChange={(useDictionary) => setDraft({ ...options, useDictionary })}
            />
            <Label htmlFor="dictation-dictionary">
              Use my local dictionary with Nemotron
            </Label>
          </div>
          <p className="text-muted-foreground text-xs">
            Nemotron uses up to 12 recent dictionary spellings. Choosing a specific
            Nemotron style applies it directly to the final text.
          </p>
          <div className="flex items-center gap-3">
            <Switch
              checked={options.livePreview}
              disabled={!data.liveReady}
              id="dictation-live-preview"
              onCheckedChange={(livePreview) => setDraft({ ...options, livePreview })}
            />
            <Label htmlFor="dictation-live-preview">Show live text while speaking</Label>
          </div>
          <p className="text-muted-foreground text-xs">
            {data.liveReady
              ? 'The live preview uses the spoken language setting and your selected model produces the final text.'
              : 'Live preview needs the Windows NeMo runtime and streaming model.'}
          </p>
          {!data.liveReady && data.liveRuntime ? (
            <Button
              disabled={download.isPending}
              onClick={() => download.mutate()}
              type="button"
              variant="outline"
            >
              {download.isPending
                ? 'Downloading live preview model…'
                : 'Download live preview model (742 MB)'}
            </Button>
          ) : null}
        </fieldset>
        <Button
          disabled={!draft || save.isPending}
          onClick={() => draft && save.mutate(draft)}
        >
          Save options
        </Button>
      </CollapsibleContent>
    </Collapsible>
  );
}
