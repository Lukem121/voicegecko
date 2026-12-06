import { Label } from '@acme/ui/components/ui/label';
import type { SpeechLanguage, SpeechStyle } from '~/services/speech-tools.service';

export const speechSelectClass =
  'h-9 w-full rounded-md border border-input bg-background px-3 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50';

export function LanguageField({
  id,
  label,
  languages,
  value,
  onChange,
  auto = false,
}: {
  id: string;
  label: string;
  languages: SpeechLanguage[];
  value: string;
  onChange: (value: string) => void;
  auto?: boolean;
}) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      <select
        className={speechSelectClass}
        id={id}
        onChange={(event) => onChange(event.target.value)}
        value={value}
      >
        {auto ? <option value="auto">Auto</option> : null}
        {languages.map(({ code, name }) => (
          <option key={code} value={code}>
            {name}
          </option>
        ))}
      </select>
    </div>
  );
}

export function StyleField({
  id,
  value,
  onChange,
}: {
  id: string;
  value: SpeechStyle;
  onChange: (value: SpeechStyle) => void;
}) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>Transcript style</Label>
      <select
        className={speechSelectClass}
        id={id}
        onChange={(event) => onChange(event.target.value as SpeechStyle)}
        value={value}
      >
        <option value="standard">Standard</option>
        <option value="verbatim">Verbatim, including fillers</option>
        <option value="readable">Readable, without fillers</option>
        <option value="technical">Technical, preserve identifiers</option>
        <option value="spoken_numbers">Spoken numbers, no punctuation</option>
      </select>
    </div>
  );
}
