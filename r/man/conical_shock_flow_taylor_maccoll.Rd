% Made by r/tools/generate.py. Do not edit.
\name{conical_shock_flow_taylor_maccoll}
\alias{conical_shock_flow_taylor_maccoll}
\alias{conical_shock_flow_taylor_maccoll_f32}
\title{conical shock flow taylor maccoll}
\description{Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.}
\usage{
conical_shock_flow_taylor_maccoll(gamma, mach, beta)
conical_shock_flow_taylor_maccoll_f32(gamma, mach, beta)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{mach}{the Mach number}
\item{beta}{the wave angle in radians}
}
\value{A named vector of numbers: cone_angle, surface_mach, surface_pressure_ratio.}
