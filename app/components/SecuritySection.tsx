"use client";

import { ScanBarcode, Shield, ShieldAlert } from "lucide-react";
import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface SecurityResult {
	name: string;
	status: string;
	value: string;
	is_secure: boolean;
}

interface SecuritySectionProps {
	onScanComplete: (results: SecurityResult[]) => void;
}

function SecuritySection({ onScanComplete }: SecuritySectionProps) {
	const [showPopup, setShowPopup] = useState(false);
	const [scanStarted, setScanStarted] = useState(false);
	const [showResults, setShowResults] = useState(false);
	const [scanResults, setScanResults] = useState<string>("");
	const [parsedResults, setParsedResults] = useState<ParsedResults | null>(
		null,
	);
	const [securityStats, setSecurityStats] = useState({
		enabled: 0,
		disabled: 0,
	});
	const [isMounted, setIsMounted] = useState(false);
	const menuRef = useRef<HTMLDivElement>(null);
	const popupRef = useRef<HTMLDivElement>(null);

	// Notification popup state
	const [showNotification, setShowNotification] = useState(false);
	const [notificationMessage, setNotificationMessage] = useState("");
	const [notificationType, setNotificationType] = useState<"error" | "success">(
		"error",
	);
	const notificationRef = useRef<HTMLDivElement>(null);

	// All useEffect hooks must be called before any conditional returns
	useEffect(() => {
		setIsMounted(true);
	}, []);

	useEffect(() => {
		function handleClickOutside(event: MouseEvent) {
			if (
				popupRef.current &&
				!popupRef.current.contains(event.target as Node)
			) {
				setShowPopup(false);
			}
			if (
				notificationRef.current &&
				!notificationRef.current.contains(event.target as Node)
			) {
				setShowNotification(false);
			}
		}

		document.addEventListener("mousedown", handleClickOutside);
		return () => {
			document.removeEventListener("mousedown", handleClickOutside);
		};
	}, []);

	useEffect(() => {}, [showPopup]);

	// Show notification helper
	const showNotificationMessage = (
		message: string,
		type: "error" | "success" = "error",
	) => {
		setNotificationMessage(message);
		setNotificationType(type);
		setShowNotification(true);
	};

	if (!isMounted) {
		return (
			<div className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 min-w-lg max-w-lg lg:max-w-2xl w-full text-white py-5 px-5 rounded-2xl">
				<div className="flex justify-between items-center mx-2">
					<div className="flex flex-row gap-4 items-center">
						<div>
							<ScanBarcode size={35} className="text-white" />
						</div>
						<div className="flex flex-col">
							<div className="font-semibold text-lg">OS Security</div>
							<div className="text-xs text-red-600">Loading...</div>
						</div>
					</div>
				</div>
			</div>
		);
	}

	const handleScanStart = async () => {
		setScanStarted(true);
		setShowResults(true);
		setShowPopup(false); // Close the popup immediately when scan starts

		try {
			const result = await invoke("scan_all_security_settings");

			console.log(result);
			setScanResults(result as string);

			// Parse JSON result to update security stats
			try {
				const scanData = JSON.parse(result as string);
				setParsedResults(scanData);
				setSecurityStats({
					enabled: scanData?.secure_count || 0,
					disabled: scanData?.insecure_count || 0,
				});

				// Pass results to parent component
				if (scanData?.results && Array.isArray(scanData.results)) {
					onScanComplete(scanData.results);
				}
			} catch (parseError) {
				console.error("Failed to parse scan results:", parseError);
				setParsedResults(null);
				// Fallback to old parsing method
				const resultStr = result as string;
				if (resultStr?.includes("SECURE")) {
					setSecurityStats({ enabled: 1, disabled: 0 });
				} else if (resultStr?.includes("INSECURE")) {
					setSecurityStats({ enabled: 0, disabled: 1 });
				} else {
					setSecurityStats({ enabled: 0, disabled: 1 });
				}
			}

			// Keep results visible
		} catch (error) {
			console.error(error);
			setScanResults(`Error: ${error}`);
			setParsedResults(null);
			// On error, show as disabled security
			setSecurityStats({ enabled: 0, disabled: 1 });

			showNotificationMessage(
				"Unable to complete security scan. Please check system permissions and try again.",
				"error",
			);
		} finally {
			setScanStarted(false);
		}
	};
	const handleScanNowClick = (e: React.MouseEvent) => {
		e.preventDefault();
		e.stopPropagation();
		setShowPopup(true);
	};

	return (
		<main className="min-w-lg max-w-lg lg:max-w-2xl">
			<div className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 w-full text-white py-5 px-5 rounded-2xl hover:shadow-red-700/50 hover:shadow-md transition-shadow duration-500">
				<div className="flex justify-between items-center mx-2">
					<div className="flex flex-row gap-4 items-center">
						<div>
							<ScanBarcode size={35} className="text-white" />
						</div>
						<div className="flex flex-col">
							<div className="font-semibold text-lg">OS Security</div>
							<div className="text-xs text-red-600">Last Scan</div>
						</div>
					</div>

					{/* Security Status Icons */}
					<div className="flex items-center gap-3">
						<div className="flex items-center gap-1">
							<Shield size={16} className="text-green-500" />
							<span className="text-green-400 text-sm font-medium">
								{securityStats.enabled}
							</span>
						</div>
						<div className="flex items-center gap-1">
							<ShieldAlert size={16} className="text-red-500" />
							<span className="text-red-400 text-sm font-medium">
								{securityStats.disabled}
							</span>
						</div>
					</div>

					<div
						className="flex flex-row gap-5 items-center relative"
						ref={menuRef}
					>
						<button
							onClick={handleScanNowClick}
							type="button"
							className="bg-slate-800 no-underline group cursor-pointer relative shadow-2xl shadow-zinc-900 rounded-full p-px text-md font-semibold leading-6 text-white inline-block min-w-32 mr-2"
						>
							<span className="absolute inset-0 overflow-hidden rounded-full">
								<span className="absolute inset-0 rounded-full bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(56,189,248,0.6)_0%,rgba(56,189,248,0)_75%)] opacity-0 transition-opacity duration-500 group-hover:opacity-100" />
							</span>
							<div className="relative flex items-center justify-center z-10 rounded-full bg-zinc-950 py-2 px-5 ring-1 ring-white/10">
								<span className="text-center">Scan Now</span>
							</div>
							<span className="absolute -bottom-0 left-[1.125rem] h-px w-[calc(100%-2.25rem)] bg-gradient-to-r from-red-400/0 via-red-400/90 to-red-400/0 transition-opacity duration-500 group-hover:opacity-40" />
						</button>
					</div>
				</div>
			</div>

			{/* Simple Results Section */}
			{showResults && (
				<div className="mt-4 w-full bg-gradient-to-r from-slate-900/80 via-slate-900/70 to-slate-900/80 rounded-xl p-4 border border-slate-700/50">
					<div className="flex items-center justify-between mb-4">
						<h3 className="text-lg font-medium text-white">Security Scan</h3>
						<button
							onClick={() => setShowResults(false)}
							className="text-slate-400 hover:text-white transition-colors text-sm"
						>
							✕ Close
						</button>
					</div>

					<div className="min-h-[200px] max-h-[400px] overflow-y-auto">
						{scanStarted ? (
							<div className="flex flex-col items-center justify-center py-8">
								<div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500 mb-4"></div>
								<p className="text-slate-300 text-sm">
									Running security scan...
								</p>
								<p className="text-slate-500 text-xs mt-2">Please wait</p>
							</div>
						) : scanResults ? (
							<div className="space-y-3">
								<div className="flex items-center gap-2 mb-4">
									<div className="w-2 h-2 bg-green-500 rounded-full"></div>
									<span className="text-sm font-medium text-green-400">
										Scan Complete
									</span>
									{parsedResults && (
										<span className="text-xs text-slate-400 ml-2">
											({parsedResults.total_checks} checks:{" "}
											{parsedResults.secure_count} secure,{" "}
											{parsedResults.insecure_count} insecure)
										</span>
									)}
								</div>

								{parsedResults && parsedResults.results ? (
									<div className="space-y-2">
										{parsedResults.results.map((result: any, index: number) => (
											<div
												key={index}
												className={`p-3 rounded-lg border ${
													result?.is_secure
														? "bg-green-900/20 border-green-700/30"
														: "bg-red-900/20 border-red-700/30"
												}`}
											>
												<div className="flex items-start justify-between">
													<div className="flex-1">
														<div className="flex items-center gap-2 mb-1">
															{result?.is_secure ? (
																<Shield size={14} className="text-green-500" />
															) : (
																<ShieldAlert
																	size={14}
																	className="text-red-500"
																/>
															)}
															<span className="text-sm font-medium text-white">
																{result?.name || "Unknown Setting"}
															</span>
														</div>
														<p
															className={`text-xs ${
																result?.is_secure
																	? "text-green-300"
																	: "text-red-300"
															}`}
														>
															{result?.status || "No status available"}
														</p>
													</div>
													<div className="text-right">
														<span className="text-xs text-slate-400">
															Value: {result?.value || "unknown"}
														</span>
													</div>
												</div>
											</div>
										))}
									</div>
								) : (
									<div className="bg-slate-950/50 p-3 rounded-lg text-sm text-slate-300 border border-slate-700/30">
										{scanResults}
									</div>
								)}
							</div>
						) : (
							<div className="flex flex-col items-center justify-center py-8">
								<div className="text-slate-400 mb-4">
									<ScanBarcode size={48} />
								</div>
								<p className="text-slate-300 text-sm">Ready to scan</p>
								<p className="text-slate-500 text-xs mt-2">
									Click "Scan Now" to start
								</p>
							</div>
						)}
					</div>
				</div>
			)}

			{/* Popup Modal */}
			{showPopup && (
				<div className="fixed inset-0 bg-black/50 flex items-center justify-center z-[9999] backdrop-blur-sm">
					<div
						ref={popupRef}
						className="bg-gradient-to-r from-slate-950/95 via-slate-950/90 to-slate-950/95 p-6 rounded-2xl shadow-2xl shadow-zinc-900 border border-white/20 max-w-md w-full mx-4 relative z-[10000]"
					>
						<h3 className="text-xl font-semibold text-white mb-4 text-center">
							Start Security Scan
						</h3>
						<p className="text-gray-300 text-sm mb-6 text-center">
							This will perform a comprehensive security scan of your system.
							The process may take a few minutes.
						</p>

						<div className="flex gap-4 justify-center">
							{/* Cancel Button */}
							<button
								onClick={() => setShowPopup(false)}
								type="button"
								className="bg-red-900 group cursor-pointer relative shadow-2xl shadow-zinc-900 rounded-full p-px text-md font-semibold leading-6 text-white inline-block min-w-24"
							>
								<span className="absolute inset-0 overflow-hidden rounded-full">
									<span className="absolute inset-0 rounded-full bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(156,163,175,0.6)_0%,rgba(156,163,175,0)_75%)] opacity-0 transition-opacity duration-500 group-hover:opacity-100" />
								</span>
								<div className="relative flex items-center justify-center z-10 rounded-full bg-zinc-950/80 py-2 px-4 ring-1 ring-white/10">
									<span className="text-center">Cancel</span>
								</div>
								<span className="absolute -bottom-0 left-[1.125rem] h-px w-[calc(100%-2.25rem)] bg-gradient-to-r from-gray-400/0 via-gray-400/90 to-gray-400/0 transition-opacity duration-500 group-hover:opacity-40" />
							</button>

							{/* Scan Button */}
							<button
								onClick={handleScanStart}
								type="button"
								disabled={scanStarted}
								className="bg-blue-900 group cursor-pointer relative shadow-2xl shadow-zinc-900 rounded-full p-px text-md font-semibold leading-6 text-white inline-block min-w-24 disabled:opacity-50 disabled:cursor-not-allowed"
							>
								<span className="absolute inset-0 overflow-hidden rounded-full">
									<span className="absolute inset-0 rounded-full bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(56,189,248,0.6)_0%,rgba(56,189,248,0)_75%)] opacity-0 transition-opacity duration-500 group-hover:opacity-100" />
								</span>
								<div className="relative flex items-center justify-center z-10 rounded-full bg-blue-950 py-2 px-4 ring-1 ring-white/10">
									<span className="text-center">
										{scanStarted ? "Scanning..." : "Scan"}
									</span>
								</div>
								<span className="absolute -bottom-0 left-[1.125rem] h-px w-[calc(100%-2.25rem)] bg-gradient-to-r from-red-400/0 via-red-400/90 to-red-400/0 transition-opacity duration-500 group-hover:opacity-40" />
							</button>
						</div>
					</div>
				</div>
			)}

			{/* Notification Popup */}
			{showNotification && (
				<div className="fixed inset-0 bg-black/50 flex items-center justify-center z-[9999] backdrop-blur-sm">
					<div
						ref={notificationRef}
						className={`p-6 rounded-2xl shadow-2xl shadow-zinc-900 border max-w-md w-full mx-4 relative z-[10000] ${
							notificationType === "error"
								? "bg-gradient-to-r from-red-950/95 via-red-950/90 to-red-950/95 border-red-500/30"
								: "bg-gradient-to-r from-green-950/95 via-green-950/90 to-green-950/95 border-green-500/30"
						}`}
					>
						<div className="flex items-start justify-between mb-4">
							<h3
								className={`text-xl font-semibold ${
									notificationType === "error"
										? "text-red-200"
										: "text-green-200"
								}`}
							>
								{notificationType === "error" ? "Scan Error" : "Scan Complete"}
							</h3>
							<button
								onClick={() => setShowNotification(false)}
								className="text-slate-400 hover:text-white transition-colors text-lg"
							>
								✕
							</button>
						</div>
						<p
							className={`text-sm mb-6 ${
								notificationType === "error" ? "text-red-300" : "text-green-300"
							}`}
						>
							{notificationMessage}
						</p>
						<div className="flex justify-center">
							<button
								onClick={() => setShowNotification(false)}
								type="button"
								className={`group cursor-pointer relative shadow-2xl shadow-zinc-900 rounded-full p-px text-md font-semibold leading-6 text-white inline-block min-w-24 ${
									notificationType === "error" ? "bg-red-800" : "bg-green-800"
								}`}
							>
								<span className="absolute inset-0 overflow-hidden rounded-full">
									<span
										className={`absolute inset-0 rounded-full opacity-0 transition-opacity duration-500 group-hover:opacity-100 ${
											notificationType === "error"
												? "bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(239,68,68,0.6)_0%,rgba(239,68,68,0)_75%)]"
												: "bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(34,197,94,0.6)_0%,rgba(34,197,94,0)_75%)]"
										}`}
									/>
								</span>
								<div
									className={`relative flex items-center justify-center z-10 rounded-full py-2 px-4 ring-1 ring-white/10 ${
										notificationType === "error"
											? "bg-red-950/80"
											: "bg-green-950/80"
									}`}
								>
									<span className="text-center">OK</span>
								</div>
							</button>
						</div>
					</div>
				</div>
			)}
		</main>
	);
}

export default SecuritySection;
