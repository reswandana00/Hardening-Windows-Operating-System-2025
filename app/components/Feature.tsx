import React, { useState, useEffect } from "react";

interface FeatureItem {
	id: string;
	name: string;
	description: string;
	isActive?: boolean;
}

interface CategoryData {
	features: FeatureItem[];
}

interface FeaturesData {
	category: {
		[key: string]: CategoryData;
	};
}

interface FeatureProps {
	mode?: string;
	onApply?: (activeFeatures: string[]) => void;
}

function Feature({ mode, onApply }: FeatureProps = {}) {
	const [featuresData, setFeaturesData] = useState<FeaturesData | null>(null);
	const [featureStates, setFeatureStates] = useState<{ [id: string]: boolean }>(
		{},
	);

	useEffect(() => {
		fetch("/data/features.json")
			.then((response) => response.json())
			.then((data: FeaturesData) => {
				setFeaturesData(data);

				// inisialisasi semua fitur jadi false
				const initialStates: { [id: string]: boolean } = {};
				Object.values(data.category).forEach((category) => {
					category.features.forEach((feature) => {
						initialStates[feature.id] = false;
					});
				});
				setFeatureStates(initialStates);
			})
			.catch((error) => console.error("Error loading features:", error));
	}, []);

	const toggleFeature = (featureId: string) => {
		setFeatureStates((prev) => ({
			...prev,
			[featureId]: !prev[featureId],
		}));
	};

	const handleApply = () => {
		const activeFeatures = Object.entries(featureStates)
			.filter(([, isActive]) => isActive)
			.map(([featureId]) => featureId);

		if (onApply) {
			onApply(activeFeatures);
		}
	};

	const getCategoryTitle = (categoryKey: string) => {
		const titles: { [key: string]: string } = {
			domain: "Keamanan Domain & Sharing",
			local: "Kontrol Lokal",
			password: "Kebijakan Password",
			storage: "Penyimpanan & Enkripsi",
			addition: "Pengaturan Tambahan",
		};
		return titles[categoryKey] || categoryKey;
	};

	if (!featuresData) {
		return (
			<main className="p-6">
				<div className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 min-w-lg max-w-lg lg:max-w-2xl text-white py-5 px-5 rounded-2xl">
					Loading features...
				</div>
			</main>
		);
	}

	return (
		<main className="p-6">
			<div className="space-y-6">
				{Object.entries(featuresData.category).map(
					([categoryKey, categoryData]) => (
						<div
							key={categoryKey}
							className="bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 text-white p-6 rounded-2xl hover:shadow-red-700/50 hover:shadow-md transition-shadow duration-500"
						>
							<h3 className="text-lg font-semibold mb-3 text-red-400">
								{getCategoryTitle(categoryKey)}
							</h3>

							<div className="space-y-3">
								{categoryData.features.map((feature) => (
									<div
										key={feature.id}
										className={`flex items-center justify-between py-2 bg-slate-900/40 rounded-lg ${
											mode === "patch"
												? "cursor-pointer hover:bg-slate-800/60"
												: ""
										}`}
										onClick={() =>
											mode === "patch" && toggleFeature(feature.id)
										}
									>
										<div className="flex-1">
											<div className="flex items-center justify-between mb-2">
												<h4 className="font-medium text-white text-sm">
													{feature.name}
												</h4>
												<span
													className={`px-2 py-0.5 text-[10px] font-semibold rounded-full ${
														featureStates[feature.id]
															? "bg-green-600 text-green-100"
															: "bg-red-600 text-red-100"
													}`}
												>
													{featureStates[feature.id] ? "ACTIVE" : "NON-ACTIVE"}
												</span>
											</div>
											<p className="text-white/80 text-xs max-w-64">
												{feature.description}
											</p>
										</div>
									</div>
								))}
							</div>
						</div>
					),
				)}
				{mode === "patch" && (
					<div className="flex justify-center mt-6">
						<button
							onClick={handleApply}
							className="bg-red-600 hover:bg-red-700 text-white font-semibold py-3 px-6 rounded-lg transition-colors duration-200"
						>
							Apply Selected Patches
						</button>
					</div>
				)}
			</div>
		</main>
	);
}

export default Feature;
