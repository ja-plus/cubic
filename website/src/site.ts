export interface SiteLink {
  repo: string
  release: string
  download: string
  changelog: string
  readme: string
  issues: string
  license: string
}

const REPO = 'https://github.com/ja-plus/cubic'

/** One place for every outbound URL, so the page components never hard-code a host. */
export const links: SiteLink = {
  repo: REPO,
  release: `${REPO}/releases/tag/v0.1.0`,
  download: `${REPO}/releases/download/v0.1.0/cubic_0.1.0_amd64.deb`,
  changelog: `${REPO}/blob/main/CHANGELOG.md`,
  readme: `${REPO}#readme`,
  issues: `${REPO}/issues`,
  license: `${REPO}/blob/main/LICENSE`,
}

export interface PageKey {
  id: string
  /** Message key of the page name, written out so `vue-tsc` can check it. */
  name: string
  /** Message key of the page description. */
  body: string
  /** Whether a dark screenshot was rendered for this page. */
  dark: boolean
}

/** The nine pages, in sidebar order — the same order the app draws them. */
export const pages: ReadonlyArray<PageKey> = [
  { id: 'overview', name: 'feature.overview.name', body: 'feature.overview.body', dark: true },
  { id: 'containers', name: 'feature.containers.name', body: 'feature.containers.body', dark: true },
  { id: 'images', name: 'feature.images.name', body: 'feature.images.body', dark: false },
  { id: 'networks', name: 'feature.networks.name', body: 'feature.networks.body', dark: false },
  { id: 'volumes', name: 'feature.volumes.name', body: 'feature.volumes.body', dark: false },
  { id: 'compose', name: 'feature.compose.name', body: 'feature.compose.body', dark: false },
  { id: 'build', name: 'feature.build.name', body: 'feature.build.body', dark: false },
  { id: 'events', name: 'feature.events.name', body: 'feature.events.body', dark: false },
  { id: 'settings', name: 'feature.settings.name', body: 'feature.settings.body', dark: false },
]

/** Screenshots are rendered per interface language; dark variants exist for the two hero pages. */
export function shotUrl(locale: string, page: string, dark = false): string {
  const suffix = dark ? '-dark' : ''
  return `${import.meta.env.BASE_URL}shots/${locale}/${page}${suffix}.webp`
}
