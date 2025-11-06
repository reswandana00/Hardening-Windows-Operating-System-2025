"use client";

import React from "react";
import {
	Shield,
	AlertTriangle,
	CheckCircle,
	Lock,
	UserCheck,
	Globe,
} from "lucide-react";
import CollapsibleList, { ListItem } from "./CollapsibleList";

function ActiveFeature() {
	const features: ListItem[] = [
		{
			id: "firewall",
			name: "Windows Firewall",
			status: "active",
			description:
				"Network protection is active and monitoring all connections",
			icon: Shield,
		},
		{
			id: "defender",
			name: "Windows Defender",
			status: "active",
			description: "Real-time protection is enabled and up to date",
			icon: CheckCircle,
		},
		{
			id: "updates",
			name: "Windows Updates",
			status: "warning",
			description: "Some updates are pending installation",
			icon: AlertTriangle,
		},
		{
			id: "bitlocker",
			name: "BitLocker Encryption",
			status: "inactive",
			description: "Drive encryption is not enabled",
			icon: Lock,
		},
		{
			id: "uac",
			name: "User Account Control",
			status: "active",
			description: "UAC is enabled and configured properly",
			icon: UserCheck,
		},
		{
			id: "smartscreen",
			name: "SmartScreen Filter",
			status: "error",
			description: "SmartScreen has been disabled or compromised",
			icon: Globe,
		},
	];

	const handleItemClick = (item: ListItem) => {
		console.log("Feature clicked:", item.name, item.customData);
		// You can add custom logic here for different features
	};

	const handleHeaderClick = () => {
		console.log("Security features header clicked");
	};

	return (
		<main>
			<CollapsibleList
				title="Active Security Features"
				subtitle={`${features.length} features monitored`}
				items={features}
				headerIcon={Shield}
				defaultExpanded={false}
				showStatusBadges={true}
				showItemIcons={true}
				allowItemExpansion={true}
				onItemClick={handleItemClick}
				onHeaderClick={handleHeaderClick}
			/>
		</main>
	);
}

export default ActiveFeature;
