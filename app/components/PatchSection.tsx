"use client";

import {
	Puzzle,
	ChevronDown,
	ChevronUp,
	Shield,
	ShieldAlert,
	RefreshCw,
	Network,
	Lock,
	User,
	Settings,
	Globe,
	Server,
	Eye,
	Wifi,
} from "lucide-react";
import React, { useRef, useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

interface SecurityResult {
	name: string;
	status: string;
	value: string;
	is_secure: boolean;
}

interface PatchSectionProps {
	scanResults?: SecurityResult[];
	isScanned: boolean;
}

function PatchSection({ scanResults = [], isScanned }: PatchSectionProps) {
	const menuRef = useRef<HTMLDivElement>(null);
	const [isExpanded, setIsExpanded] = useState(false);
	const [isApplying, setIsApplying] = useState(false);
	const [showRestartMessage, setShowRestartMessage] = useState(false);
	const [appliedPatches, setAppliedPatches] = useState<string[]>([]);
	const [isMounted, setIsMounted] = useState(false);

	// Notification popup state
	const [showNotification, setShowNotification] = useState(false);
	const [notificationMessage, setNotificationMessage] = useState("");
	const [notificationType, setNotificationType] = useState<"error" | "success">(
		"success",
	);
	const notificationRef = useRef<HTMLDivElement>(null);

	// Track desired states for each setting (user's intended changes)
	const [desiredStates, setDesiredStates] = useState<{
		[key: string]: boolean;
	}>({});

	// Track if there are pending changes
	const [hasChanges, setHasChanges] = useState(false);

	// Category expansion state
	const [expandedCategories, setExpandedCategories] = useState<{
		[key: string]: boolean;
	}>({});

	// Prevent hydration mismatches
	useEffect(() => {
		setIsMounted(true);
	}, []);

	// Close notification on outside click
	useEffect(() => {
		function handleClickOutside(event: MouseEvent) {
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

	// Show notification helper
	const showNotificationMessage = (
		message: string,
		type: "error" | "success" = "success",
	) => {
		setNotificationMessage(message);
		setNotificationType(type);
		setShowNotification(true);
	};

	// Security parameter categories
	const securityCategories = {
		"Access Control": {
			icon: <Lock size={16} className="text-blue-400" />,
			description: "User access and authentication controls",
			settings: [
				"EveryoneIncludesAnonymous", "RestrictAnonymous", "LimitBlankPasswordUse", 
				"DisablePasswordSaving", "DisableDomainCreds", "UACEnabled", "GuestAccount",
				"DontDisplayLastUserName", "DisableCAD", "CachedLogonsCount"
			]
		},
		"Network Security": {
			icon: <Network size={16} className="text-green-400" />,
			description: "Network protocols and communication security",
			settings: [
				"SMBServerSignature", "SMBServerSignatureRequired", "SMBClientSignature",
				"RequireSignOrSeal", "NTLMMinClientSec", "NTLMMinServerSec", "NoLMHash",
				"SynAttackProtect", "EnableICMPRedirect"
			]
		},
		"System Security": {
			icon: <Settings size={16} className="text-purple-400" />,
			description: "Core system and registry security settings",
			settings: [
				"EnableFirewall", "AutoReboot", "SecureDesktop", "ScreenSaverGracePeriod",
				"EnforceShellExtensionSecurity", "ShutdownWithoutLogon", "ProcessCreationIncludeCmdLine",
				"SecurityLogWarningLevel", "WindowsErrorReporting"
			]
		},
		"Remote Access": {
			icon: <Globe size={16} className="text-orange-400" />,
			description: "Remote access and terminal services controls",
			settings: [
				"DisableCdm", "DisableCcm", "DisableCpm", "DisableLPT", "SingleSessionPerUser",
				"AuthenticateRetries", "RemoteRegistryService"
			]
		},
		"Hardware Control": {
			icon: <Server size={16} className="text-cyan-400" />,
			description: "Physical device and media access controls",
			settings: [
				"NoDriveTypeAutoRun", "AllocateFloppies", "AllocateCDRoms", "LocalProfile"
			]
		},
		"Updates & Maintenance": {
			icon: <RefreshCw size={16} className="text-yellow-400" />,
			description: "Windows Updates and system maintenance",
			settings: [
				"WindowsUpdateAUOptions"
			]
		}
	};

	// Helper function to categorize results
	const categorizeResults = (results: SecurityResult[]) => {
		const categorized: { [key: string]: SecurityResult[] } = {};
		
		// Initialize categories
		Object.keys(securityCategories).forEach(category => {
			categorized[category] = [];
		});
		
		// Categorize each result
		results.forEach(result => {
			let assigned = false;
			Object.entries(securityCategories).forEach(([categoryName, categoryData]) => {
				if (categoryData.settings.includes(result.name)) {
					categorized[categoryName].push(result);
					assigned = true;
				}
			});
			
			// If not categorized, put in System Security as fallback
			if (!assigned) {
				categorized["System Security"].push(result);
			}
		});
		
		return categorized;
	};

	// Toggle category expansion
	const toggleCategory = (category: string) => {
		setExpandedCategories(prev => ({
			...prev,
			[category]: !prev[category]
		}));
	};

	// Initialize desired states when scan results change
	useEffect(() => {
		if (scanResults && scanResults.length > 0) {
			const initialStates: { [key: string]: boolean } = {};
			scanResults.forEach((result) => {
				if (result?.name) {
					initialStates[result.name] = result.is_secure;
				}
			});
			setDesiredStates(initialStates);
			setHasChanges(false);
		}
	}, [scanResults]);

	// Check if there are changes compared to current states
	useEffect(() => {
		const changes = scanResults.some((result) => {
			if (result?.name) {
				return desiredStates[result.name] !== result.is_secure;
			}
			return false;
		});
		setHasChanges(changes);
	}, [desiredStates, scanResults]);

	if (!isMounted) {
		return (
			<div className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 min-w-lg max-w-lg lg:max-w-2xl text-white py-5 px-5 rounded-2xl">
				<div className="flex justify-between items-center mx-2">
					<div className="flex flex-row gap-4 items-center">
						<div>
							<Puzzle size={35} className="text-white" />
						</div>
						<div className="flex flex-col">
							<div className="font-semibold text-lg">System Patches</div>
							<div className="text-xs text-orange-600">Loading...</div>
						</div>
					</div>
				</div>
			</div>
		);
	}

	const toggleExpanded = () => {
		setIsExpanded(!isExpanded);
	};

	// Toggle individual setting without applying immediately
	const handleToggleDesiredState = (settingName: string) => {
		if (!settingName) return;

		setDesiredStates((prev) => ({
			...prev,
			[settingName]: !prev[settingName],
		}));
	};

	// Apply all changes at once
	const handleApplyChanges = async () => {
		setIsApplying(true);
		const changedSettings: string[] = [];

		try {
			for (const result of scanResults) {
				if (result?.name && desiredStates[result.name] !== result.is_secure) {
					await invoke("apply_security_patch", {
						settingName: result.name,
						enable: desiredStates[result.name],
					});
					changedSettings.push(result.name);
				}
			}

			if (changedSettings.length > 0) {
				setAppliedPatches((prev) => [...prev, ...changedSettings]);
				setShowRestartMessage(true);
				showNotificationMessage(
					`Successfully applied ${changedSettings.length} security changes. A system restart may be required for all changes to take effect.`,
					"success",
				);
			} else {
				showNotificationMessage(
					"No changes to apply. All settings are already in their desired state.",
					"success",
				);
			}
		} catch (error) {
			console.error("Failed to apply changes:", error);
			showNotificationMessage(
				"Failed to apply security changes. Please ensure you're running as administrator and try again.",
				"error",
			);
		} finally {
			setIsApplying(false);
		}
	};

	return (
		<main>
			<div className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 min-w-lg max-w-lg lg:max-w-2xl text-white py-5 px-5 rounded-2xl hover:shadow-red-700/50 hover:shadow-md transition-shadow duration-500">
				<div className="flex justify-between items-center mx-2">
					<div className="flex flex-row gap-4 items-center">
						<div>
							<Puzzle size={35} className="text-white" />
						</div>
						<div className="flex flex-col">
							<div className="font-semibold text-lg">System Patches</div>
							<div className="text-xs text-orange-600">
								{isScanned
									? `${scanResults.length} settings available`
									: "Scan first to see available patches"}
							</div>
						</div>
					</div>

					<div
						className="flex flex-row gap-2 items-center relative"
						ref={menuRef}
					>
						<button
							onClick={toggleExpanded}
							disabled={!isScanned}
							className={`bg-slate-800 no-underline group cursor-pointer relative shadow-2xl shadow-zinc-900 rounded-full p-px text-md font-semibold leading-6 text-white inline-block min-w-32 mr-2 ${
								!isScanned ? "opacity-50 cursor-not-allowed" : ""
							}`}
						>
							<span className="absolute inset-0 overflow-hidden rounded-full">
								<span className="absolute inset-0 rounded-full bg-[image:radial-gradient(75%_100%_at_50%_0%,rgba(56,189,248,0.6)_0%,rgba(56,189,248,0)_75%)] opacity-0 transition-opacity duration-500 group-hover:opacity-100" />
							</span>
							<div className="relative flex items-center justify-center z-10 rounded-full bg-zinc-950 py-2 px-5 ring-1 ring-white/10">
								<span className="text-center">
									{isScanned ? (isExpanded ? "Hide" : "Patch!") : "Scan First"}
								</span>
							</div>
							<span className="absolute -bottom-0 left-[1.125rem] h-px w-[calc(100%-2.25rem)] bg-gradient-to-r from-red-400/0 via-red-400/90 to-red-400/0 transition-opacity duration-500 group-hover:opacity-40" />
						</button>
					</div>
				</div>

				{/* Collapsible Patch Section */}
				<div
					className={`transition-all duration-300 ease-out ${
						isExpanded ? "opacity-100 mt-5" : "max-h-0 opacity-0 overflow-hidden"
					}`}
				>
					{/* Restart Message */}
					{showRestartMessage && (
						<div className="mb-4 p-3 bg-orange-900/30 border border-orange-700/50 rounded-lg">
							<div className="flex items-center gap-2">
								<RefreshCw size={16} className="text-orange-400" />
								<span className="text-orange-300 text-sm font-medium">
									System Restart Required
								</span>
							</div>
							<p className="text-orange-200 text-xs mt-1">
								Some changes require a system restart to take effect.
							</p>
						</div>
					)}

					{/* Categorized Security Settings List */}
					<div className="relative">
						<div 
							className="max-h-[70vh] overflow-y-auto pr-2 space-y-4"
							style={{
								scrollbarWidth: 'thin',
								scrollbarColor: '#64748b #1e293b'
							}}
						>
							{scanResults && Array.isArray(scanResults) && (() => {
								const categorizedResults = categorizeResults(scanResults);
								
								return Object.entries(categorizedResults).map(([categoryName, categoryResults]) => {
									if (categoryResults.length === 0) return null;
									
									const categoryInfo = securityCategories[categoryName as keyof typeof securityCategories];
									const isExpanded = expandedCategories[categoryName];
									const secureCount = categoryResults.filter(r => r.is_secure).length;
									const totalCount = categoryResults.length;
									
									return (
										<div key={categoryName} className="border border-slate-700/50 rounded-lg overflow-hidden">
											{/* Category Header */}
											<button
												onClick={() => toggleCategory(categoryName)}
												className="w-full p-4 bg-slate-800/50 hover:bg-slate-800/70 transition-colors duration-200 flex items-center justify-between"
											>
												<div className="flex items-center gap-3">
													{categoryInfo?.icon}
													<div className="text-left">
														<h3 className="text-sm font-semibold text-white">{categoryName}</h3>
														<p className="text-xs text-slate-400">{categoryInfo?.description}</p>
													</div>
												</div>
												<div className="flex items-center gap-3">
													<div className="text-xs text-slate-300">
														<span className="text-green-400">{secureCount}</span>
														/
														<span className="text-slate-400">{totalCount}</span>
													</div>
													{isExpanded ? (
														<ChevronUp size={16} className="text-slate-400" />
													) : (
														<ChevronDown size={16} className="text-slate-400" />
													)}
												</div>
											</button>
											
											{/* Category Content */}
											<div className={`transition-all duration-300 ease-out ${
												isExpanded ? "max-h-[1000px] opacity-100" : "max-h-0 opacity-0 overflow-hidden"
											}`}>
												<div className="p-2 space-y-2 bg-slate-900/30">
													{categoryResults.map((result, index) => (
														<div
															key={`${categoryName}-${index}`}
															className={`p-3 rounded-lg border transition-all duration-200 ${
																result?.is_secure
																	? "bg-green-900/20 border-green-700/30"
																	: "bg-red-900/20 border-red-700/30"
															} ${
																appliedPatches.includes(result?.name || "")
																	? "ring-2 ring-blue-500/50"
																	: ""
															}`}
														>
															<div className="flex items-center justify-between">
																<div className="flex-1">
																	<div className="flex items-center gap-3 mb-1">
																		{result?.is_secure ? (
																			<Shield size={14} className="text-green-500" />
																		) : (
																			<ShieldAlert size={14} className="text-red-500" />
																		)}
																		<span className="text-sm font-medium text-white">
																			{result?.name || "Unknown Setting"}
																		</span>
																		{appliedPatches.includes(result?.name || "") && (
																			<span className="text-xs bg-blue-600 text-blue-100 px-2 py-1 rounded">
																				Applied
																			</span>
																		)}
																	</div>
																	<p
																		className={`text-xs mb-1 ${
																			result?.is_secure ? "text-green-300" : "text-red-300"
																		}`}
																	>
																		{result?.status || "No status available"}
																	</p>
																	<div className="text-xs text-slate-400">
																		Value: {result?.value || "unknown"}
																	</div>
																</div>
																<div className="ml-4">
																	<button
																		onClick={() =>
																			handleToggleDesiredState(result?.name || "")
																		}
																		disabled={!result?.name}
																		className={`relative inline-flex h-5 w-9 items-center rounded-full transition-colors focus:outline-none ${
																			desiredStates[result?.name || ""]
																				? "bg-green-600"
																				: "bg-red-600"
																		} ${!result?.name ? "opacity-50" : "hover:opacity-80"}`}
																	>
																		<span
																			className={`inline-block h-3 w-3 transform rounded-full bg-white transition-transform ${
																				desiredStates[result?.name || ""]
																					? "translate-x-5"
																					: "translate-x-1"
																			}`}
																		/>
																	</button>
																	<div className="text-xs text-center mt-1 text-slate-400">
																		{desiredStates[result?.name || ""] ? "ON" : "OFF"}
																		{desiredStates[result?.name || ""] !==
																			result?.is_secure && (
																			<div className="text-yellow-400 text-xs">
																				{desiredStates[result?.name || ""]
																					? "Enable"
																					: "Disable"}
																			</div>
																		)}
																	</div>
																</div>
															</div>
														</div>
													))}
												</div>
											</div>
										</div>
									);
								});
							})()}
						</div>
						
						{/* Scroll indicator gradient */}
						{scanResults && scanResults.length > 5 && (
							<div className="absolute bottom-0 left-0 right-0 h-4 bg-gradient-to-t from-slate-950/80 to-transparent pointer-events-none" />
						)}
					</div>					{/* Apply Changes Button */}
					{hasChanges && (
						<div className="mt-6 flex justify-center">
							<button
								onClick={handleApplyChanges}
								disabled={isApplying}
								className="bg-blue-600 hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed text-white font-medium py-2 px-6 rounded-lg transition-colors duration-200 flex items-center gap-2"
							>
								{isApplying ? (
									<>
										<div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white"></div>
										Applying Changes...
									</>
								) : (
									<>
										<Puzzle size={16} />
										Apply All Changes
									</>
								)}
							</button>
						</div>
					)}
				</div>
			</div>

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
								{notificationType === "error" ? "Patch Error" : "Patch Applied"}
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

export default PatchSection;
