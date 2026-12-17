% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach_from_density_ratio}
\alias{normal_shock_mach_from_density_ratio}
\alias{normal_shock_mach_from_density_ratio_f32}
\title{normal shock mach from density ratio}
\description{Tells you how fast the flow was before a straight shock, when you know the density jump.}
\usage{
normal_shock_mach_from_density_ratio(gamma, ratio)
normal_shock_mach_from_density_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).}
}
\value{The Mach number before the shock (no unit), at least 1.}
