"use client";

import React, { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ChartRadialText } from "./radial-chart";

interface SystemInfo {
	device_name: string;
	device_type: string;
	last_scan_date: string;
}

interface SecurityResult {
	name: string;
	status: string;
	value: string;
	is_secure: boolean;
}

interface ScanData {
	total_checks: number;
	secure_count: number;
	insecure_count: number;
	results: SecurityResult[];
}

interface SecOverviewProps {
	scanData?: ScanData | null;
}

function SecOverview({ scanData }: SecOverviewProps) {
	const [systemInfo, setSystemInfo] = useState<SystemInfo | null>(null);
	const [isMounted, setIsMounted] = useState(false);

	useEffect(() => {
		setIsMounted(true);
	}, []);

	useEffect(() => {
		const fetchSystemInfo = async () => {
			try {
				const result = await invoke<string>("get_system_info");
				const info = JSON.parse(result);
				setSystemInfo(info);
			} catch (error) {
				console.error("Failed to get system info:", error);
				// Fallback system info
				setSystemInfo({
					device_name: "Unknown Device",
					device_type: "Computer",
					last_scan_date: new Date().toISOString(),
				});
			}
		};

		if (isMounted) {
			fetchSystemInfo();
		}
	}, [isMounted]);

	if (!isMounted) {
		return (
			<main className="">
				<ChartRadialText systemInfo={null} scanData={null} />
			</main>
		);
	}

	return (
		<main className="">
			<ChartRadialText systemInfo={systemInfo} scanData={scanData} />
		</main>
	);
}

export default SecOverview;
