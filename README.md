# MaxAnnolyzer
Curating MAxO HPO Diagnostic Annotations.

## Run the GUI application in development mode
```bash 
npm run tauri dev
```

Also see the [documention](https://p2gx.github.io/maxannolyzer/).




In  tauri.conf.json
app:
 "withGlobalTauri": true, =>
  gives the app access to tauri API via
    const invoke = window.__TAURI__.core.invole*/

tailwind
Run this in your Angular project's root (the one with package.json):
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init

adapt the tailwind.config.js file that is generate
content: [
    "./src/**/*.{html,ts}",
  ],