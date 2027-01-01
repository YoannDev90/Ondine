export interface DocPage {
  slug: string;
  title: string;
  short: string;
  summary: string;
}

export const pages: DocPage[] = [
  {
    slug: 'start',
    title: 'Start here',
    short: 'Start',
    summary: 'What Ondine is, the five words the rest of the documentation uses, and the shape of a scene.',
  },
  {
    slug: 'language',
    title: 'The language',
    short: 'Language',
    summary: 'Every layer, parameter, default and range, plus folds, the finish, let bindings, rules, actions and easings.',
  },
  {
    slug: 'signals',
    title: 'Signals',
    short: 'Signals',
    summary: 'All 42 signals: what each measures, its scale, what it needs to work, and thresholds that read well.',
  },
  {
    slug: 'running',
    title: 'Running Ondine',
    short: 'Running',
    summary: 'Commands, configuration files, transports, the HTTP API, the Plasma package and troubleshooting.',
  },
  {
    slug: 'architecture',
    title: 'How it works',
    short: 'Inside',
    summary: 'How a scene becomes pixels: the compiler, the daemon, the solver, the wire format and the host.',
  },
];

export const repo = 'https://github.com/YoannDev90/Ondine';

const base = import.meta.env.BASE_URL;

export const href = (path = '') => base + path.replace(/^\//, '');

export const pageFor = (slug: string) => pages.find((page) => page.slug === slug);
