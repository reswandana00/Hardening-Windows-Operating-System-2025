# Hardening Windows Operating System 2025

A comprehensive Windows security hardening tool built with Next.js and Tauri. This application provides automated security configurations and monitoring for Windows systems.

## Features

- **Security Audit**: Comprehensive security assessment tools
- **Automated Hardening**: Apply security configurations automatically
- **Policy Management**: Manage local and domain security policies
- **Password Security**: Enforce strong password policies
- **System Monitoring**: Real-time security status monitoring

## Technology Stack

- **Frontend**: Next.js 15 with React 19
- **Desktop App**: Tauri v2
- **Styling**: Tailwind CSS
- **Charts**: Recharts
- **Icons**: Lucide React

## Getting Started

### Prerequisites

- Node.js (v18 or higher)
- Rust (latest stable)
- Windows 10/11

### Installation

1. Clone the repository:
```bash
git clone https://github.com/reswandana00/Hardening-Windows-Operating-System-2025.git
cd Hardening-Windows-Operating-System-2025
```

2. Install dependencies:
```bash
npm install
```

3. Run the development server:
```bash
npm run dev
```

4. For Tauri desktop app:
```bash
npm run tauri dev
```

### Building for Production

- Web application: `npm run build`
- Desktop application: `npm run tauri build`

## Security Tools Included

- **Security Audit Script**: `tools/security_audit.py`
- **Password Management**: Various VBS and batch scripts
- **Registry Modifications**: Automated registry hardening
- **Domain Configuration**: Domain security settings

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Disclaimer

This tool is designed for legitimate security hardening purposes. Users are responsible for ensuring compliance with their organization's policies and applicable laws.
