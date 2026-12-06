import SectionWrapper from '~/app/_landing/section-wrapper';

export default function PrivacyPolicyPage() {
  return (
    <SectionWrapper className="py-12">
      <article className="prose prose-neutral mx-auto dark:prose-invert">
        <h1>Privacy policy</h1>
        <p>Social Freak Limited operates VoiceGecko. It is registered in England and Wales under company number 14659411.</p>

        <h2>Desktop app</h2>
        <p>VoiceGecko processes speech on your computer. Dictation history, dictionary entries, and app settings are stored on that device. You can delete entries from the app or remove its local data. VoiceGecko has no account system or hosted dictation database.</p>
        <p>Installing a model or checking for updates connects to the download provider, such as GitHub or Hugging Face. Those requests include the connection information needed to deliver the files. Audio and transcripts are processed separately on your device.</p>

        <h2>Website and support</h2>
        <p>Vercel hosts the website and processes requests to deliver it. The site stores your theme preference in your browser. External links take you to services that publish their own privacy notices.</p>
        <p>If you contact us, we use the contact information and message you choose to share to respond. We keep correspondence as needed to handle the request and meet applicable legal obligations.</p>

        <h2>Former hosted service</h2>
        <p>The hosted database has been retired. A restricted, encrypted backup was retained. Historical payment records may also be retained separately for accounting or legal purposes. The <a href="https://github.com/Lukem121/voicegecko/blob/fae8b00b/apps/web/src/app/(unauthenticated)/terms/privacy-policy/page.tsx">previous privacy policy</a> is available in the repository history.</p>

        <h2>Contact and rights</h2>
        <p>Email <a href="mailto:privacy@voicegecko.dev">privacy@voicegecko.dev</a> to ask about your personal data, request access or correction, or exercise other applicable data protection rights. You can also contact the <a href="https://ico.org.uk/">UK Information Commissioner’s Office</a>.</p>
      </article>
    </SectionWrapper>
  );
}
