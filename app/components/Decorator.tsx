import { useState, useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import type { Window } from "@tauri-apps/api/window";
import { Minus, Square, X, Shield, ShieldAlert } from "lucide-react";

interface DecoratorProps {
	title?: string;
}

export default function Decorator({
	title = "Windows Hardening",
}: DecoratorProps) {
	const [currentWindow, setCurrentWindow] = useState<Window | null>(null);
	const [isMounted, setIsMounted] = useState(false);
	const [isTauri, setIsTauri] = useState(false);
	const [isAdmin, setIsAdmin] = useState(false);
	const [showTooltip, setShowTooltip] = useState(false);

	useEffect(() => {
		setIsMounted(true);

		// Initialize window and check Tauri environment
		const initializeWindow = async () => {
			try {
				// Try to get the current window - if this works, we're in Tauri
				const win = getCurrentWindow();
				setCurrentWindow(win);
				setIsTauri(true);

				// Check if running as admin
				try {
					const adminStatus = await invoke<boolean>("is_running_as_admin");
					setIsAdmin(adminStatus);
				} catch (error) {
					console.error("Failed to check admin status:", error);
					setIsAdmin(false);
				}
			} catch (error) {
				console.error("Not in Tauri environment:", error);
				setCurrentWindow(null);
				setIsTauri(false);
				setIsAdmin(false);
			}
		};

		initializeWindow();
	}, []);

	const handleDragStart = async () => {
		if (currentWindow && isTauri) {
			try {
				await currentWindow.startDragging();
			} catch (error) {
				console.error("Failed to start dragging:", error);
			}
		}
	};

	// Don't render until mounted to prevent hydration issues
	if (!isMounted) {
		return (
			<div className="fixed top-0 left-0 right-0 z-30 flex items-center justify-between bg-slate-900 text-white py-4 px-5 h-16">
				<div className="font-bold flex-1 select-none">
					<div className="flex flex-row gap-4 items-center">
						<div>{title}</div>
					</div>
				</div>
			</div>
		);
	}

	return (
		<div className="fixed top-0 left-0 right-0 z-30 flex items-center justify-between bg-slate-900 text-white py-4 px-5 h-16">
			<div
				className={`font-bold flex-1 select-none ${
					isTauri ? "cursor-move" : ""
				}`}
				onMouseDown={isTauri ? handleDragStart : undefined}
			>
				<div className="flex flex-row gap-4 items-center">
					<div>{title}</div>
					{isTauri && (
						<div className="relative">
							{isAdmin ? (
								<div className="flex items-center gap-1 bg-yellow-600/20 border border-yellow-600/30 text-yellow-300 px-2 py-1 rounded text-xs">
									<Shield size={12} />
									<span>Admin</span>
								</div>
							) : (
								<div
									className="flex items-center gap-1 bg-red-600/20 border border-red-600/30 text-red-300 px-2 py-1 rounded text-xs cursor-help"
									onMouseEnter={() => setShowTooltip(true)}
									onMouseLeave={() => setShowTooltip(false)}
								>
									<ShieldAlert size={12} />
									<span>Not Admin</span>
									{showTooltip && (
										<div className="absolute top-full left-1/2 transform -translate-x-1/2 mt-2 bg-gray-900 text-white text-xs rounded-lg px-3 py-2 whitespace-nowrap border border-gray-700 shadow-lg z-50">
											<div className="text-center">
												<div className="font-semibold text-red-300">
													Administrator Required
												</div>
												<div className="text-gray-300 mt-1">
													Run as admin to patch security settings
												</div>
											</div>
											<div className="absolute bottom-full left-1/2 transform -translate-x-1/2 w-0 h-0 border-l-4 border-r-4 border-b-4 border-transparent border-b-gray-900"></div>
										</div>
									)}
								</div>
							)}
						</div>
					)}
				</div>
			</div>
			{/* Show window controls if we're in Tauri */}
			{isTauri && (
				<div className="flex space-x-2">
					<button
						onClick={() => currentWindow?.minimize()}
						disabled={!currentWindow}
						className="hover:bg-gray-700 px-2 py-2 rounded disabled:opacity-50"
					>
						<Minus size={16} />
					</button>
					<button
						onClick={() => currentWindow?.toggleMaximize()}
						disabled={!currentWindow}
						className="hover:bg-gray-700 px-2 py-2 rounded disabled:opacity-50"
					>
						<Square size={16} />
					</button>
					<button
						onClick={() => currentWindow?.close()}
						disabled={!currentWindow}
						className="hover:bg-red-700 px-2 py-2 rounded disabled:opacity-50"
					>
						<X size={16} />
					</button>
				</div>
			)}
		</div>
	);
}
