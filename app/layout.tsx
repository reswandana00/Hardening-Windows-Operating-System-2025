"use client";

import { Geist, Geist_Mono } from "next/font/google";
import Decorator from "./components/Decorator";
import "./globals.css";

const geistSans = Geist({
	variable: "--font-geist-sans",
	subsets: ["latin"],
});

const geistMono = Geist_Mono({
	variable: "--font-geist-mono",
	subsets: ["latin"],
});

export default function RootLayout({
	children,
}: Readonly<{
	children: React.ReactNode;
}>) {
	return (
		<html lang="en" className="dark">
			<body
				className={`${geistSans.variable} ${geistMono.variable} antialiased min-h-screen`}
			>
				<div className="relative h-screen bg-slate-800">
					{/* Fixed Header/Decorator */}
					<Decorator />

					{/* Main Content Area - Full width */}
					<main className="pt-16 h-full bg-slate-800 overflow-auto scrollbar-hide">
						{children}
					</main>
				</div>
			</body>
		</html>
	);
}
