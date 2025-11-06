"use client";

import { useState } from "react";
import SecOverview from "./components/SecOverview";
import SecuritySection from "./components/SecuritySection";
import PatchSection from "./components/PatchSection";

interface SecurityResult {
	name: string;
	status: string;
	value: string;
	is_secure: boolean;
}

export default function Home() {
	const [scanResults, setScanResults] = useState<SecurityResult[]>([]);
	const [isScanned, setIsScanned] = useState(false);

	const handleScanComplete = (results: SecurityResult[]) => {
		setScanResults(results);
		setIsScanned(true);
	};

	// Prepare scan data for SecOverview
	const scanData =
		isScanned && scanResults.length > 0
			? {
					total_checks: scanResults.length,
					secure_count: scanResults.filter((r) => r.is_secure).length,
					insecure_count: scanResults.filter((r) => !r.is_secure).length,
					results: scanResults,
			  }
			: null;

	return (
		<main>
			<div className="p-6 mx-5 my-5">
				<div>
					<div className="text-white/60 text-xl font-bold mb-10 shadow-red-500">
						Security Overview
					</div>
					<div className="relative flex flex-col gap-5 lg:flex-row lg:items-start">
						<div className="flex-1 lg:order-2">
							<SecOverview scanData={scanData} />
						</div>
						<div className="flex-1 lg:order-1 space-y-5">
							<SecuritySection onScanComplete={handleScanComplete} />
							<PatchSection scanResults={scanResults} isScanned={isScanned} />
						</div>
					</div>
				</div>
			</div>
		</main>
	);
}
