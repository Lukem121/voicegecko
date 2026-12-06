import { buttonVariants } from '@acme/ui/components/ui/button';
import { FaWindows } from 'react-icons/fa';
import SectionHeader from '~/app/_landing/section-header';
import SectionWrapper from '~/app/_landing/section-wrapper';

const releases = 'https://github.com/Lukem121/voicegecko-releases/releases';

export default function DownloadPage() {
  return (
    <SectionWrapper className="py-10">
      <SectionHeader eyebrow="Windows" heading="Download VoiceGecko" description="Free, open-source dictation for Windows." />
      <div className="mx-auto max-w-lg space-y-4 text-center">
        <a className={buttonVariants({ size: 'lg' })} href={releases}>
          <FaWindows aria-hidden />
          Windows releases on GitHub
        </a>
        <p className="text-muted-foreground text-sm">
          For a first installation, choose the Windows installer from the newest Full release.
          Full installers include a local transcription model.
        </p>
      </div>
    </SectionWrapper>
  );
}
