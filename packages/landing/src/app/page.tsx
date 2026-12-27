import type { Metadata, NextPage } from 'next';
import type { FC } from 'react';
import CTA from '@/components/molecules/CTA';
import Features from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import {
  PiBrowser,
  PiChartLine,
  PiClock,
  PiGithubLogo,
  PiShieldCheck,
  PiSidebarSimple,
} from 'react-icons/pi';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const GITHUB = 'https://github.com/hieudoanm/companion.claude.ai';
const EXTENSION = `${GITHUB}/tree/master/packages/extensions/browsers`;

const FEATURES = [
  {
    icon: PiSidebarSimple,
    title: 'Floating usage widget',
    body: 'A small widget pinned to the corner of claude.ai shows your current plan usage at a glance — no tab-switching, no guesswork.',
  },
  {
    icon: PiClock,
    title: 'Both windows tracked',
    body: 'The 5-hour session limit and the weekly allowance are separate buckets. The widget surfaces both so you know which one is actually constraining you.',
  },
  {
    icon: PiChartLine,
    title: 'Usage over time',
    body: 'See how your consumption moves through the day — spot the hours when the session window resets and plan heavy tasks around it.',
  },
  {
    icon: PiShieldCheck,
    title: 'Local-only, minimal permissions',
    body: 'The extension only runs on claude.ai, reads the usage data the page already loads, and asks for the minimum permissions. Open source — audit it yourself.',
  },
];

const STEPS = [
  {
    title: 'Install the extension',
    body: 'Grab the Chromium or Firefox build from the downloads page — or load the source build unpacked in developer mode.',
    snippet: 'claude-companion → chrome://extensions → Load unpacked',
  },
  {
    title: 'Open claude.ai',
    body: 'The content script detects the usage payload the app already fetches and renders the widget — nothing extra is requested from Anthropic.',
    snippet: 'content script → usage payload → widget',
  },
  {
    title: 'Glance, plan, chat',
    body: 'Session window at 90%? Time to wrap up or wait for the reset. Weekly window healthy? Go ahead and start that long refactor.',
    snippet: '5h session · weekly window · reset timers',
  },
];

const StepCard: FC<{ step: (typeof STEPS)[number]; index: number }> = ({
  step,
  index,
}) => (
  <article className="card border-base-300 bg-base-100 rounded-2xl border p-6">
    <span className="text-accent mb-2 block font-mono text-sm font-semibold">
      {String(index + 1).padStart(2, '0')}
    </span>
    <h3 className="text-base-content m-0 mb-2 text-lg font-bold">
      {step.title}
    </h3>
    <p className="text-base-content/60 text-sm">{step.body}</p>
    <code className="border-base-300 bg-base-200 text-base-content/60 mt-4 block overflow-x-auto rounded-lg border px-3 py-2 font-mono text-xs">
      {step.snippet}
    </code>
  </article>
);

const WidgetCard: FC = () => (
  <div className="border-base-300 bg-base-100 mx-auto w-full max-w-sm rounded-2xl border shadow-xl">
    <div className="border-base-300 flex items-center gap-4 border-b px-5 py-4">
      <div className="bg-primary/10 text-primary flex h-12 w-12 items-center justify-center rounded-lg">
        <PiChartLine className="h-6 w-6" />
      </div>
      <div className="min-w-0">
        <p className="text-base-content m-0 truncate text-base font-bold">
          Claude Companion
        </p>
        <p className="text-base-content/50 m-0 truncate font-mono text-xs">
          widget · claude.ai
        </p>
      </div>
      <a
        href="/downloads/"
        className="text-primary ml-auto shrink-0 text-xs font-semibold">
        downloads ↗
      </a>
    </div>
    <div className="divide-base-300 divide-y">
      <div className="px-5 py-3">
        <div className="mb-1.5 flex items-center justify-between">
          <span className="text-base-content/70 text-sm">5-hour session</span>
          <span className="text-base-content text-sm font-semibold tabular-nums">
            62%
          </span>
        </div>
        <div className="bg-base-200 h-2 overflow-hidden rounded-full">
          <div className="bg-primary h-full w-[62%] rounded-full" />
        </div>
        <p className="text-base-content/50 mt-1.5 mb-0 text-xs">
          resets in 1h 42m
        </p>
      </div>
      <div className="px-5 py-3">
        <div className="mb-1.5 flex items-center justify-between">
          <span className="text-base-content/70 text-sm">Weekly window</span>
          <span className="text-base-content text-sm font-semibold tabular-nums">
            34%
          </span>
        </div>
        <div className="bg-base-200 h-2 overflow-hidden rounded-full">
          <div className="bg-secondary h-full w-[34%] rounded-full" />
        </div>
        <p className="text-base-content/50 mt-1.5 mb-0 text-xs">
          resets in 4d 6h
        </p>
      </div>
      <div className="flex items-center gap-3 px-5 py-3">
        <PiBrowser className="text-base-content/40 h-4 w-4" />
        <span className="text-base-content/70 text-sm">
          Runs only on claude.ai
        </span>
        <span className="text-success ml-auto text-xs font-semibold">
          scoped
        </span>
      </div>
    </div>
  </div>
);

const HomePage: NextPage = () => (
  <main>
    <Hero
      title="Know your Claude limits before you hit them."
      description="Claude Companion is a free, open-source browser extension that shows your Claude plan usage — the 5-hour session window and the weekly allowance — in a floating widget on claude.ai."
      primary={{ label: 'Download the extension', href: '/downloads/' }}
      secondary={{ label: 'View source', href: GITHUB, external: true }}
      stats={[
        { value: 'MV2 + MV3', label: 'manifest builds' },
        { value: '2', label: 'browser families' },
        { value: 'MIT', label: 'open source' },
      ]}>
      <WidgetCard />
    </Hero>

    <section id="features" className="bg-base-200 py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <Features
          title="What it does"
          description="One widget, two numbers that matter — how much of your session and weekly Claude allowance is left."
          features={FEATURES}
        />
      </div>
    </section>

    <section id="how-it-works" className="py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="How it works"
          description="The extension piggybacks on data claude.ai already loads — no extra requests, no accounts."
        />
        <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
          {STEPS.map((step, i) => (
            <StepCard key={step.title} step={step} index={i} />
          ))}
        </div>
      </div>
    </section>

    <section className="py-20">
      <div className="mx-auto w-full max-w-3xl px-5">
        <div className="card border-base-300 bg-base-100 rounded-2xl border p-6 text-center">
          <div className="bg-accent/10 text-accent mx-auto mb-3 flex h-11 w-11 items-center justify-center rounded-lg">
            <PiGithubLogo className="h-6 w-6" />
          </div>
          <h3 className="text-base-content m-0 mb-2 text-lg font-bold">
            Open source, hackable
          </h3>
          <p className="text-base-content/60 mx-auto mb-4 max-w-md text-sm">
            TypeScript end to end — content script, background worker, and a
            widget renderer. Issues and pull requests welcome.
          </p>
          <a
            href={EXTENSION}
            target="_blank"
            rel="noreferrer"
            className="btn btn-outline btn-sm">
            Browse the source
          </a>
        </div>
      </div>
    </section>

    <CTA
      title="Stop guessing at your limits."
      description="Install Claude Companion and the next time you open claude.ai, your remaining allowance is already on screen."
      primary={{ label: 'Get the extension', href: '/downloads/' }}
      secondary={{ label: 'View source', href: GITHUB, external: true }}
    />
  </main>
);

export default HomePage;
