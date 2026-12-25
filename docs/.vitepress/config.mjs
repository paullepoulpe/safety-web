import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'safety-web',
  description: 'Review browser API calls in JavaScript and TypeScript.',
  base: '/safety-web/',
  head: [['link', { rel: 'icon', href: '/safety-web/mark.svg' }]],
  themeConfig: {
    logo: '/mark.svg',
    search: { provider: 'local' },
    socialLinks: [{ icon: 'github', link: 'https://github.com/paullepoulpe/safety-web' }],
    nav: [
      {text: 'Review', link: '/rules'}, {text: 'Rules', link: '/catalogue'},
      {text: 'tsqr', link: 'https://paullepoulpe.github.io/tsqr/'}
    ],
    sidebar: [
      { text: 'Start here', items: [
        {text: 'Overview', link: '/'}, {text: 'Install and scan', link: '/scan'},
        {text: 'Review findings', link: '/rules'}, {text: 'CI and JSON', link: '/ci'}
      ]},
      { text: 'Browser security', items: [
        {text: 'Evidence and trust', link: '/trust'}, {text: 'Choosing a fix', link: '/fixes'}
      ]},
      { text: 'Rule catalogue', items: [
        {text: 'All rule IDs', link: '/catalogue'}, {text: 'HTML and attributes', link: '/html'},
        {text: 'Code and workers', link: '/code'}, {text: 'Resources, content and CSS', link: '/content'},
        {text: 'Navigation and trust', link: '/navigation'}
      ]},
      { text: 'Integration', items: [
        {text: 'Embed the policy', link: '/embed'}, {text: 'Benchmarks', link: '/bench'}
      ]}
    ]
  }
})
