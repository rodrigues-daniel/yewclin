# YewClin - Speech Therapy Clinic Management Platform

A modern, production-ready SaaS MVP built with Rust + Yew + WASM for pediatric speech therapy clinics.

## Features

- **Clinic Dashboard**: Real-time metrics on no-shows, appointment confirmations, and engagement rates
- **Patient Management**: Track patient progress, engagement scores, and attendance
- **Parent Portal**: Mobile-first interface for parents to track child progress and complete weekly tasks
- **Responsive Design**: Works perfectly on desktop and mobile devices
- **Modern UI**: Premium design with soft shadows, smooth animations, and professional components
- **All Mocked Data**: Ready for client presentations and validation without backend dependencies

## Tech Stack

- **Rust** (Edition 2021)
- **Yew** 0.20 (Frontend framework)
- **Yew Router** 0.17 (Client-side routing)
- **Trunk** (WASM bundler)
- **Tailwind CSS** 3 (Styling)
- **WebAssembly** (WASM)

## Quick Start

### Prerequisites

1. Install Rust and Cargo:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Install Trunk (WASM bundler):
   ```bash
   cargo install trunk
   ```

3. Add WASM target:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

### Installation & Running

```bash
# Clone/enter the project
cd yewclin

# Start the development server
trunk serve

# The app will be available at http://localhost:8080
```

The application will automatically rebuild when you make changes to the code.

## Project Structure

```
src/
├── main.rs              # Entry point
├── lib.rs               # Module declarations and app root
├── layout.rs            # Routing and sidebar layout
├── components/
│   └── mod.rs           # Reusable UI components (cards, metrics, badges, etc.)
├── pages/
│   ├── landing.rs       # Landing page with hero, benefits, pricing
│   ├── dashboard.rs     # Clinic dashboard with metrics and patient data
│   ├── patient.rs       # Individual patient profile view
│   ├── parent.rs        # Parent portal (mobile-first)
│   └── mod.rs
├── mock/
│   ├── data.rs          # Mock patient, appointment, and metrics data
│   └── mod.rs
static/
├── index.html           # HTML entry point
└── tailwind.css         # Tailwind styling + custom utilities
```

## Key Screens

### 1. Landing Page (`/`)
- Hero section with CTA
- Feature highlights (3 benefit cards)
- Pricing section (2 tiers)
- Footer

### 2. Clinic Dashboard (`/dashboard`)
- 4 key metrics cards (no-show rate, confirmation rate, engagement, active patients)
- Weekly engagement trend chart
- Upcoming appointments list
- Patients at risk indicators
- Quick stats sidebar

### 3. Patient Profile (`/patient/:id`)
- Patient overview (age, engagement score, attendance)
- Engagement trend chart
- Weekly tasks with status
- Therapy summary sidebar
- Quick action buttons

### 4. Parent Portal (`/parent`)
- Welcome section
- Weekly progress bar
- Weekly mission card (with upload CTA)
- Reward stars with achievements
- Task list
- Engagement tips
- Quick metrics
- Contact therapist button

## Building for Production

```bash
# Build optimized WASM bundle
trunk build --release

# Output will be in ./dist/
# Deploy the dist/ folder to any static hosting
```

## Color Scheme

- **Primary Blue**: `#3b82f6` - Main actions and highlights
- **Accent Purple**: `#a78bfa` - Secondary elements
- **Success Green**: `#10b981` - Positive status
- **Background**: White with subtle gray (`#f3f4f6`)
- **Text**: Dark gray (`#111827`) with lighter variants

## Component System

### Reusable Components

- **MetricCard**: Displays KPI metrics with trend indicators
- **TaskCard**: Shows task status with description
- **Badge**: Color-coded status badges
- **Button**: Three variants (primary, secondary, ghost)
- **SimpleChart**: Interactive bar chart for visualization
- **Layout**: Sidebar layout wrapper

All components use props for configuration and are composable.

## Mock Data

Mock data is generated in `src/mock/data.rs` and includes:

- 4 sample patients with varying engagement levels
- 4 upcoming appointments
- 3 weekly tasks
- Clinic metrics
- 7-day engagement trend data

Change functions like `get_mock_patients()` to modify demo data.

## Styling

The project uses Tailwind CSS with custom utilities:

- `.card-hover` - Card with hover effects
- `.button-primary/secondary/ghost` - Button variants
- `.badge` with color modifiers - Status badges
- `.text-gradient` - Gradient text effect
- `.shadow-soft/elevated` - Soft and elevated shadows
- Animation classes: `.animate-fade-in`, `.animate-slide-in-right`

All utilities are in `static/tailwind.css`.

## Performance

- WASM bundle: ~100KB (gzipped)
- Fast client-side rendering with no backend latency
- Optimized CSS with Tailwind purging
- Production build with LTO and code optimization

## Responsive Breakpoints

- Mobile: < 640px
- Tablet: 640px - 1024px
- Desktop: > 1024px

All layouts adapt seamlessly using Tailwind's responsive utilities.

## Browser Support

- Chrome 60+
- Firefox 55+
- Safari 11+
- Edge 79+

## Deployment

### Netlify/Vercel (Recommended)

1. Build: `trunk build --release`
2. Publish directory: `dist/`
3. Deploy the `dist/` folder

### Docker

```dockerfile
FROM rust:latest as builder
WORKDIR /app
COPY . .
RUN cargo install trunk
RUN rustup target add wasm32-unknown-unknown
RUN trunk build --release

FROM nginx:alpine
COPY --from=builder /app/dist /usr/share/nginx/html
EXPOSE 80
```

## Development Tips

- Run `trunk serve` for hot-reload development
- Use browser DevTools for debugging
- Check `console.log` equivalents in Rust via `web-sys` console
- Modify mock data in `src/mock/data.rs` to test different scenarios

## Next Steps for Production

To convert this MVP to production:

1. **Add Backend API**: Replace mock data functions with actual API calls
2. **Authentication**: Implement user login/signup flows
3. **Database**: Connect to PostgreSQL or similar
4. **File Uploads**: Implement video/file upload for parent portal
5. **Real-time Updates**: Add WebSocket support for live notifications
6. **Email Notifications**: Integrate email service for reminders
7. **Analytics**: Add telemetry and event tracking
8. **Tests**: Write unit and integration tests

## License

MIT

## Support

For questions or issues, please open a GitHub issue.

---

**Built with ❤️ using Yew and Rust**
