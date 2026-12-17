% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_density_ratio}
\alias{normal_shock_density_ratio}
\alias{normal_shock_density_ratio_f32}
\title{normal shock density ratio}
\description{Tells you how much denser the gas gets across a straight shock.}
\usage{
normal_shock_density_ratio(gamma, mach)
normal_shock_density_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio rho2/rho1, the density after the shock over the density before it (no unit).}
