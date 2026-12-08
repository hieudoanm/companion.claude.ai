import type { Metadata } from 'next';
import type { FC } from 'react';
import {
  PiAppleLogo,
  PiGithubLogo,
  PiLinuxLogo,
  PiBrowser,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type {
  DownloadCell,
  DownloadSection,
} from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download Claude Usage Widget — the free, open-source browser extension that shows your Claude plan usage — and the claude-companion CLI for Claude Code and OpenCode, both part of Claude Companion.',
  alternates: { canonical: '/downloads/' },
};

const REPO = 'https://github.com/hieudoanm/companion.claude.ai';
const RELEASES = `${REPO}/releases/latest/download`;
const EXTENSION = `${REPO}/tree/master/packages/extensions/browsers`;

const EXTENSION_CELLS: DownloadCell[] = [
  {
    name: 'Chromium',
    icon: PiBrowser,
    desc: 'Chrome, Edge, Brave, Arc — Manifest V3 build.',
    assets: [
      { label: '.crx', href: `${RELEASES}/claude-usage-v3.crx` },
      { label: '.zip', href: `${RELEASES}/claude-usage-v3.zip` },
    ],
  },
  {
    name: 'Firefox',
    icon: PiBrowser,
    desc: 'Firefox and other WebExtensions-compatible browsers — Manifest V2 build.',
    assets: [
      { label: '.xpi', href: `${RELEASES}/claude-usage-v2.xpi` },
      { label: '.zip', href: `${RELEASES}/claude-usage-v2.zip` },
    ],
  },
  {
    name: 'Source',
    icon: PiGithubLogo,
    desc: 'Build it yourself — the extension is plain TypeScript + webpack.',
    assets: [
      { label: 'Repository', href: EXTENSION },
      { label: 'Latest release', href: `${REPO}/releases/latest` },
    ],
  },
];

const CLI_CELLS: DownloadCell[] = [
  {
    name: 'macOS (Apple Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'binary',
        href: `${RELEASES}/cli-claude-companion-aarch64-apple-darwin`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Intel-based Macs.',
    assets: [
      {
        label: 'binary',
        href: `${RELEASES}/cli-claude-companion-x86_64-apple-darwin`,
      },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux distributions.',
    assets: [
      {
        label: 'binary',
        href: `${RELEASES}/cli-claude-companion-x86_64-unknown-linux-gnu`,
      },
      {
        label: 'binary (ARM64)',
        href: `${RELEASES}/cli-claude-companion-aarch64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/cli-claude-companion-x86_64-pc-windows-msvc.exe`,
      },
      {
        label: 'ARM64 (.exe)',
        href: `${RELEASES}/cli-claude-companion-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const SECTIONS: DownloadSection[] = [
  {
    title: 'CLI',
    icon: PiTerminal,
    cells: CLI_CELLS,
    dropdown: true,
    note: (
      <p className="text-base-content/60 mt-6 text-sm">
        The CLI runs a localhost proxy that aggregates free-tier LLM providers.
        Point Claude Code or OpenCode at it with{' '}
        <code>claude-companion setup --agent claude-code</code> (or{' '}
        <code>opencode</code>).
      </p>
    ),
  },
  {
    title: 'Browser Extensions',
    icon: PiBrowser,
    cells: EXTENSION_CELLS,
    dropdown: true,
  },
];

const INSTALL_SH = `curl -fsSL ${REPO}/raw/master/scripts/install.sh | bash`;
const INSTALL_CLI = `${INSTALL_SH} -s -- --cli`;

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Downloads"
    tagline="Claude Usage Widget — a free, open-source browser extension that shows your Claude plan usage — plus the claude-companion CLI, a local proxy that puts free-tier LLM providers behind Claude Code and OpenCode."
    releaseUrl={`${REPO}/releases/latest`}
    sections={SECTIONS}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install from the command line',
        content: (
          <>
            <p className="text-base-content/60 mb-4 text-sm">
              One script detects your OS and architecture, downloads the right
              asset from the latest release, and installs it:
            </p>
            <pre className="bg-base-300 mb-4 overflow-x-auto rounded-lg p-4 font-mono text-sm">
              <code>{INSTALL_SH}</code>
            </pre>
            <p className="text-base-content/60 mb-4 text-sm">
              Add <code>--cli</code> to install the{' '}
              <code>claude-companion</code> binary instead of the browser
              extension:
            </p>
            <pre className="bg-base-300 overflow-x-auto rounded-lg p-4 font-mono text-sm">
              <code>{INSTALL_CLI}</code>
            </pre>
            <p className="text-base-content/60 text-sm">
              CLI source lives in{' '}
              <a href={`${REPO}/tree/master/crates`} className="text-primary">
                crates/
              </a>{' '}
              — build with{' '}
              <code>cargo build --release -p claude-companion-cli</code>.
            </p>
          </>
        ),
      },
    ]}
  />
);

export default Downloads;
