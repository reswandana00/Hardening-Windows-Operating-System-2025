"use client";

import React, { useState } from "react";
import { ChevronDown, ChevronUp, LucideIcon } from "lucide-react";

export interface ListItem {
	id: string;
	name: string;
	status?: "active" | "inactive" | "warning" | "error" | "info";
	description?: string;
	icon?: LucideIcon;
	customData?: unknown;
}

export interface CollapsibleListProps {
	title: string;
	subtitle?: string;
	items: ListItem[];
	headerIcon?: LucideIcon;
	defaultExpanded?: boolean;
	showStatusBadges?: boolean;
	showItemIcons?: boolean;
	allowItemExpansion?: boolean;
	customStatusColors?: {
		[key: string]: {
			icon: string;
			badge: string;
			border: string;
		};
	};
	onItemClick?: (item: ListItem) => void;
	onHeaderClick?: () => void;
	className?: string;
	itemClassName?: string;
	headerClassName?: string;
}

const defaultStatusColors = {
	active: {
		icon: "text-green-400",
		badge: "bg-green-500/20 text-green-300",
		border: "border-green-500/30 hover:border-green-500/50",
	},
	warning: {
		icon: "text-yellow-400",
		badge: "bg-yellow-500/20 text-yellow-300",
		border: "border-yellow-500/30 hover:border-yellow-500/50",
	},
	error: {
		icon: "text-red-400",
		badge: "bg-red-500/20 text-red-300",
		border: "border-red-500/30 hover:border-red-500/50",
	},
	inactive: {
		icon: "text-gray-400",
		badge: "bg-gray-500/20 text-gray-300",
		border: "border-gray-500/30 hover:border-gray-500/50",
	},
	info: {
		icon: "text-blue-400",
		badge: "bg-blue-500/20 text-blue-300",
		border: "border-blue-500/30 hover:border-blue-500/50",
	},
};

function CollapsibleList({
	title,
	subtitle,
	items,
	headerIcon: HeaderIcon,
	defaultExpanded = false,
	showStatusBadges = true,
	showItemIcons = true,
	allowItemExpansion = true,
	customStatusColors,
	onItemClick,
	onHeaderClick,
	className = "",
	itemClassName = "",
	headerClassName = "",
}: CollapsibleListProps) {
	const [isExpanded, setIsExpanded] = useState(defaultExpanded);
	const [expandedItems, setExpandedItems] = useState<Set<string>>(new Set());

	const statusColors = { ...defaultStatusColors, ...customStatusColors };

	const toggleExpanded = () => {
		setIsExpanded(!isExpanded);
		onHeaderClick?.();
	};

	const toggleItemExpanded = (itemId: string) => {
		if (!allowItemExpansion) return;

		const newExpanded = new Set(expandedItems);
		if (newExpanded.has(itemId)) {
			newExpanded.delete(itemId);
		} else {
			newExpanded.add(itemId);
		}
		setExpandedItems(newExpanded);
	};

	const handleItemClick = (item: ListItem) => {
		// Always toggle if expansion is allowed and item has description
		if (allowItemExpansion && item.description) {
			toggleItemExpanded(item.id);
		}

		// Call custom handler if provided
		if (onItemClick) {
			onItemClick(item);
		}
	};

	const getStatusIcon = (item: ListItem) => {
		if (!showItemIcons) return null;

		if (item.icon) {
			const IconComponent = item.icon;
			const colorClass =
				item.status && item.status in statusColors
					? statusColors[item.status as keyof typeof statusColors]?.icon ||
					  "text-gray-400"
					: "text-gray-400";
			return <IconComponent size={16} className={colorClass} />;
		}

		return null;
	};

	const getStatusColor = (status?: string) => {
		if (!status || !(status in statusColors))
			return "border-gray-500/30 hover:border-gray-500/50";
		return (
			statusColors[status as keyof typeof statusColors]?.border ||
			"border-gray-500/30 hover:border-gray-500/50"
		);
	};

	const getStatusBadge = (status?: string) => {
		if (!showStatusBadges || !status || !(status in statusColors)) return null;

		const badgeClass =
			statusColors[status as keyof typeof statusColors]?.badge ||
			"bg-gray-500/20 text-gray-300";

		return (
			<span className={`text-xs px-2 py-1 rounded-full ${badgeClass}`}>
				{status.charAt(0).toUpperCase() + status.slice(1)}
			</span>
		);
	};

	return (
		<div
			className={`bg-gradient-to-r from-slate-950/70 via-slate-950/60 to-slate-950/80 min-w-lg max-w-lg lg:max-w-2xl text-white py-5 px-5 rounded-2xl hover:shadow-red-700/50 hover:shadow-md transition-shadow duration-500 ${className}`}
		>
			{/* Header */}
			<div
				className={`flex justify-between items-center cursor-pointer hover:bg-slate-800/50 rounded-lg p-3 transition-colors duration-200 ${headerClassName}`}
				onClick={toggleExpanded}
			>
				<div className="flex items-center gap-3">
					{HeaderIcon && <HeaderIcon size={20} className="text-blue-400" />}
					<div>
						<h3 className="text-lg font-semibold">{title}</h3>
						{subtitle && <p className="text-sm text-white/60">{subtitle}</p>}
					</div>
				</div>
				<div className="flex items-center gap-2">
					<span className="text-xs text-white/40">
						{isExpanded ? "Collapse" : "Expand"}
					</span>
					{isExpanded ? (
						<ChevronUp size={18} className="text-white/60" />
					) : (
						<ChevronDown size={18} className="text-white/60" />
					)}
				</div>
			</div>

			{/* Collapsible Content */}
			<div
				className={`transition-all duration-300 ease-out overflow-hidden ${
					isExpanded ? "max-h-[1000px] opacity-100" : "max-h-0 opacity-0"
				}`}
			>
				<div className="mt-4 space-y-2">
					{items.map((item) => (
						<div
							key={item.id}
							className={`border rounded-lg transition-all duration-200 ${getStatusColor(
								item.status,
							)} bg-slate-900/40 ${itemClassName}`}
						>
							{/* Item Header */}
							<div
								className="flex justify-between items-center p-3 cursor-pointer hover:bg-slate-800/30 transition-colors duration-200"
								onClick={() => handleItemClick(item)}
							>
								<div className="flex items-center gap-3">
									{getStatusIcon(item)}
									<span className="font-medium">{item.name}</span>
								</div>
								<div className="flex items-center gap-2">
									{getStatusBadge(item.status)}
									{allowItemExpansion &&
										item.description &&
										(expandedItems.has(item.id) ? (
											<ChevronUp size={14} className="text-white/40" />
										) : (
											<ChevronDown size={14} className="text-white/40" />
										))}
								</div>
							</div>

							{/* Item Content */}
							{allowItemExpansion && item.description && (
								<div
									className={`transition-all duration-200 overflow-hidden ${
										expandedItems.has(item.id)
											? "max-h-32 opacity-100"
											: "max-h-0 opacity-0"
									}`}
								>
									<div className="px-3 pb-3 pt-0">
										<p className="text-sm text-white/70 leading-relaxed">
											{item.description}
										</p>
									</div>
								</div>
							)}
						</div>
					))}
				</div>
			</div>
		</div>
	);
}

export default CollapsibleList;
